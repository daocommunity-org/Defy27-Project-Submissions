//! Fetches a single sponsor organization by ID.

use uuid::Uuid;

use crate::dto::v1::admin::sponsors::SponsorDto;
use crate::errors::{AppError, AppResult};
use crate::repositories::sponsors as sponsors_repo;
use crate::state::AppState;

/// Returns the sponsor organization matching `sponsor_id`, or `404 NOT_FOUND`.
pub async fn get_sponsor(state: &AppState, sponsor_id: Uuid) -> AppResult<SponsorDto> {
    let sponsor = sponsors_repo::find_sponsor_by_id(&state.db, sponsor_id)
        .await?
        .ok_or_else(|| AppError::NotFound("sponsor organization not found".to_string()))?;
    Ok(SponsorDto::from(sponsor))
}
