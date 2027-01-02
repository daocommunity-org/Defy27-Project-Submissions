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
    /// Display timestamp for when submissions open (used for `phase` and countdown timers).
    pub start_at: DateTime<FixedOffset>,
    /// Display deadline timestamp for submissions (used for `phase` and countdown timers).
    pub end_at: DateTime<FixedOffset>,
    /// Display release timestamp for the public showcase (used for countdown timers).
    pub showcase_release_at: DateTime<FixedOffset>,
    /// Minimum allowed team size.
    pub min_team_size: i32,
    /// Maximum allowed team size.
    pub max_team_size: i32,
    /// Authoritative server timestamp used to compute `phase` and client countdown offsets.
    pub server_now: DateTime<FixedOffset>,
    /// Current lifecycle phase (`UPCOMING`, `ACTIVE`, or `ENDED`).
    pub phase: EventPhase,
    /// Whether team and submission writes are currently allowed (manual admin switch).
    pub submissions_open: bool,
    /// Whether the public project showcase is currently open (manual admin switch).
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
            submissions_open: model.submissions_open,
            showcase_open: model.showcase_open,
            updated_at: model.updated_at,
        }
    }
}
