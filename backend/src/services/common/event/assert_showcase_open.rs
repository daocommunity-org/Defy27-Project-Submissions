//! Guard enforcing that the public project showcase is currently open.

use chrono::{DateTime, FixedOffset};
use sea_orm::ConnectionTrait;

use crate::errors::{AppError, AppResult};
use crate::models::event_settings;
use crate::repositories::event as event_repo;

/// Fails closed with `403 FORBIDDEN` unless `event_settings` exists and
/// `now >= showcase_release_at`.
///
/// Uses a non-locking read; mutating endpoints requiring strict serialization
/// against concurrent release-time edits should lock the row first.
pub async fn assert_showcase_open<C: ConnectionTrait>(
    db: &C,
    now: DateTime<FixedOffset>,
) -> AppResult<event_settings::Model> {
    let settings = event_repo::find_event_settings(db)
        .await?
        .ok_or_else(|| AppError::Forbidden("event settings not configured".to_string()))?;

    if now < settings.showcase_release_at {
        return Err(AppError::Forbidden(
            "project showcase is not open yet".to_string(),
        ));
    }

    Ok(settings)
}
