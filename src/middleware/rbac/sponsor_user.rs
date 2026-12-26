//! Typed Axum extractor guaranteeing an authenticated `SPONSOR` linked to a sponsor organization.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use uuid::Uuid;

use crate::errors::AppError;
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::state::AppState;

/// Handler extractor succeeding only for authenticated `SPONSOR` sessions with a `sponsor_id`.
#[derive(Clone, Debug)]
pub struct SponsorUser {
    /// Verified authentication context.
    pub auth: AuthContext,
    /// Sponsor organization ID linked to the user's allowlist entry.
    pub sponsor_id: Uuid,
}

impl FromRequestParts<AppState> for SponsorUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth = AuthContext::from_request_parts(parts, state).await?;
        if auth.role != PlatformRole::Sponsor {
            return Err(AppError::Forbidden("SPONSOR role required".to_string()));
        }
        let sponsor_id = auth.sponsor_id.ok_or(AppError::Unauthenticated)?;
        Ok(Self { auth, sponsor_id })
    }
}
