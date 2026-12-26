//! Shared role membership check helper invoked by RBAC middleware guards.

use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;

/// Verifies `auth.role` is in `allowed` (and `sponsor_id` is present for `SPONSOR`),
/// caches `auth` in request extensions so downstream middleware/handlers avoid duplicate DB lookups,
/// and forwards the request.
pub async fn check_roles(
    auth: AuthContext,
    allowed: &[PlatformRole],
    mut req: Request,
    next: Next,
) -> AppResult<Response> {
    if !allowed.contains(&auth.role) {
        return Err(AppError::Forbidden(format!(
            "role `{:?}` is not permitted to access this resource",
            auth.role
        )));
    }

    if auth.role == PlatformRole::Sponsor && auth.sponsor_id.is_none() {
        return Err(AppError::Unauthenticated);
    }

    req.extensions_mut().insert(auth);
    Ok(next.run(req).await)
}
