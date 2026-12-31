//! Public read service for singleton `event_settings`.

use chrono::Utc;

use crate::dto::v1::event::EventSettingsDto;
use crate::errors::{AppError, AppResult};
use crate::repositories::event as event_repo;
use crate::state::AppState;

/// Fetches public event settings and computes authoritative server-side phase/open flags.
pub async fn get_event_settings(state: &AppState) -> AppResult<EventSettingsDto> {
    let model = event_repo::find_event_settings(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("event settings not configured".to_string()))?;

    Ok(EventSettingsDto::from_model(
        &model,
        Utc::now().fixed_offset(),
    ))
}
