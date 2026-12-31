//! Typed Axum extractor guaranteeing an authenticated `OC` or `ADMIN` staff user.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::errors::AppError;
use crate::middleware::auth::AuthContext;
use crate::middleware::rbac::RolePolicy;
use crate::state::AppState;

/// Handler extractor succeeding only for authenticated `ADMIN` or `OC` sessions.
#[derive(Clone, Debug)]
pub struct OcOrAdminUser(pub AuthContext);

impl FromRequestParts<AppState> for OcOrAdminUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth = AuthContext::from_request_parts(parts, state).await?;
        if !RolePolicy::is_staff(auth.role) {
            return Err(AppError::Forbidden("OC or ADMIN role required".to_string()));
        }
        Ok(Self(auth))
    }
}
