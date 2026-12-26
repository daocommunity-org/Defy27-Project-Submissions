//! Route middleware allowing `OC` and root `ADMIN` staff accounts.

use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;

use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::rbac::check_roles;
use crate::models::enums::PlatformRole;

/// Restricts a route to authenticated `ADMIN` or `OC` sessions.
pub async fn require_oc_or_admin_middleware(
    auth: AuthContext,
    req: Request,
    next: Next,
) -> AppResult<Response> {
    check_roles(auth, &[PlatformRole::Admin, PlatformRole::Oc], req, next).await
}
