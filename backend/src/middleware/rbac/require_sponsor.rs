//! Route middleware allowing only `SPONSOR` accounts linked to a sponsor organization.

use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;

use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::rbac::check_roles;
use crate::models::enums::PlatformRole;

/// Restricts a route to authenticated `SPONSOR` sessions with a valid `sponsor_id`.
pub async fn require_sponsor_middleware(
    auth: AuthContext,
    req: Request,
    next: Next,
) -> AppResult<Response> {
    check_roles(auth, &[PlatformRole::Sponsor], req, next).await
}
