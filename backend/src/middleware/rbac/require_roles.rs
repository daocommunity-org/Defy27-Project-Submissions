//! Generic role-checking Axum middleware for `PlatformRole` authorization.

use axum::extract::{FromRequestParts, Request, State};
use axum::middleware::Next;
use axum::response::Response;

use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::rbac::{RequireRolesState, check_roles};

/// Route-level middleware enforcing `cfg.allowed` roles via [`check_roles()`].
pub async fn require_roles_middleware(
    State(cfg): State<RequireRolesState>,
    req: Request,
    next: Next,
) -> AppResult<Response> {
    let (mut parts, body) = req.into_parts();
    let auth = AuthContext::from_request_parts(&mut parts, &cfg.state).await?;
    let req = Request::from_parts(parts, body);
    check_roles(auth, cfg.allowed, req, next).await
}
