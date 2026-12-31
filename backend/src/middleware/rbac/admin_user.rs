//! Typed Axum extractor guaranteeing an authenticated root `ADMIN`.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::errors::AppError;
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::state::AppState;

/// Handler extractor succeeding only for authenticated `ADMIN` sessions.
#[derive(Clone, Debug)]
pub struct AdminUser(pub AuthContext);

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth = AuthContext::from_request_parts(parts, state).await?;
        if auth.role != PlatformRole::Admin {
            return Err(AppError::Forbidden("ADMIN role required".to_string()));
        }
        Ok(Self(auth))
    }
}
