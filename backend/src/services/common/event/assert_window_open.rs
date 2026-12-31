//! Guard enforcing that the event submission window is currently open.

use chrono::{DateTime, FixedOffset};
use sea_orm::ConnectionTrait;

use crate::errors::{AppError, AppResult};
use crate::models::event_settings;
use crate::repositories::event as event_repo;

/// Fails closed with `403 FORBIDDEN` unless `event_settings` exists and
/// `start_at <= now < end_at`.
///
/// Uses a non-locking read; future mutating team/submission transactions that
/// require strict serialization against concurrent deadline shortening should
/// fetch the row via `find_event_settings_for_update`.
pub async fn assert_event_window_open<C: ConnectionTrait>(
    db: &C,
    now: DateTime<FixedOffset>,
) -> AppResult<event_settings::Model> {
    let settings = event_repo::find_event_settings(db)
        .await?
        .ok_or_else(|| AppError::Forbidden("event settings not configured".to_string()))?;

    if now < settings.start_at {
        return Err(AppError::Forbidden("event has not started yet".to_string()));
    }
    if now >= settings.end_at {
        return Err(AppError::Forbidden(
            "event submission window has ended".to_string(),
        ));
    }

    Ok(settings)
}
