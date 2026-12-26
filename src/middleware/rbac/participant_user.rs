//! Typed Axum extractor guaranteeing an authenticated `PARTICIPANT`.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::errors::AppError;
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::state::AppState;

/// Handler extractor succeeding only for authenticated `PARTICIPANT` sessions.
#[derive(Clone, Debug)]
pub struct ParticipantUser(pub AuthContext);

impl FromRequestParts<AppState> for ParticipantUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth = AuthContext::from_request_parts(parts, state).await?;
        if auth.role != PlatformRole::Participant {
            return Err(AppError::Forbidden("PARTICIPANT role required".to_string()));
        }
        Ok(Self(auth))
    }
}
