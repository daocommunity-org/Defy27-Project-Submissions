//! Route-level Axum middleware enforcing session authentication, CSRF, and `Origin`/`Referer`.

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::Response;

use crate::errors::AppResult;
use crate::middleware::auth::{AuthContext, verify_csrf_and_origin};
use crate::state::AppState;

/// Verifies `AuthContext` plus `Origin`/`Referer` and `X-CSRF-Token`, caching `AuthContext`
/// in request extensions so downstream handlers avoid redundant DB lookups.
pub async fn require_csrf_middleware(
    State(state): State<AppState>,
    auth: AuthContext,
    mut req: Request,
    next: Next,
) -> AppResult<Response> {
    verify_csrf_and_origin(req.headers(), &state, &auth.session)?;
    req.extensions_mut().insert(auth);
    Ok(next.run(req).await)
}
