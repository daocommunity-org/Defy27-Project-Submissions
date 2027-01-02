//! Guard enforcing that the event submission window is currently open.

use chrono::{DateTime, FixedOffset};
use sea_orm::ConnectionTrait;

use crate::errors::{AppError, AppResult};
use crate::models::event_settings;
use crate::repositories::event as event_repo;

/// Fails closed with `403 FORBIDDEN` unless `event_settings` exists and the manual
/// `submissions_open` switch is enabled.
///
/// Uses a non-locking read; future mutating team/submission transactions that
/// require strict serialization against concurrent switch toggles should
/// fetch the row via `find_event_settings_for_update`.
pub async fn assert_event_window_open<C: ConnectionTrait>(
    db: &C,
    _now: DateTime<FixedOffset>,
) -> AppResult<event_settings::Model> {
    let settings = event_repo::find_event_settings(db)
        .await?
        .ok_or_else(|| AppError::Forbidden("event settings not configured".to_string()))?;

    if !settings.submissions_open {
        return Err(AppError::Forbidden(
            "event submissions are currently closed".to_string(),
        ));
    }

    Ok(settings)
}
