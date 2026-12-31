//! Public response DTO for `GET /api/v1/event`.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;

use crate::dto::v1::event::EventPhase;
use crate::models::event_settings;

/// Public event settings and server-computed countdown/lock state.
///
/// Intentionally omits internal `createdBy` / `updatedBy` actor UUIDs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventSettingsDto {
    /// Event display name.
    pub name: String,
    /// Event display timezone identifier.
    pub timezone: String,
    /// Active rules version label.
    pub rules_version: String,
    /// Event rules document in Markdown.
    pub rules_markdown: String,
    /// Timestamp when team and submission actions open.
    pub start_at: DateTime<FixedOffset>,
    /// Hard deadline when team and submission actions lock.
    pub end_at: DateTime<FixedOffset>,
    /// Mandatory timestamp when the public showcase opens.
    pub showcase_release_at: DateTime<FixedOffset>,
    /// Minimum allowed team size.
    pub min_team_size: i32,
    /// Maximum allowed team size.
    pub max_team_size: i32,
    /// Authoritative server timestamp used to compute `phase` and open flags.
    pub server_now: DateTime<FixedOffset>,
    /// Current lifecycle phase (`UPCOMING`, `ACTIVE`, or `ENDED`).
    pub phase: EventPhase,
    /// Whether team and submission writes are currently open (`startAt <= serverNow < endAt`).
    pub submissions_open: bool,
    /// Whether the public project showcase is currently open (`serverNow >= showcaseReleaseAt`).
    pub showcase_open: bool,
    /// Last update timestamp of the event settings.
    pub updated_at: DateTime<FixedOffset>,
}

impl EventSettingsDto {
    /// Builds a public [`EventSettingsDto`] from a database model and authoritative `now`.
    pub fn from_model(model: &event_settings::Model, now: DateTime<FixedOffset>) -> Self {
        let phase = EventPhase::from_window(now, model.start_at, model.end_at);
        Self {
            name: model.name.clone(),
            timezone: model.timezone.clone(),
            rules_version: model.rules_version.clone(),
            rules_markdown: model.rules_markdown.clone(),
            start_at: model.start_at,
            end_at: model.end_at,
            showcase_release_at: model.showcase_release_at,
            min_team_size: model.min_team_size,
            max_team_size: model.max_team_size,
            server_now: now,
            phase,
            submissions_open: phase == EventPhase::Active,
            showcase_open: now >= model.showcase_release_at,
            updated_at: model.updated_at,
        }
    }
}
