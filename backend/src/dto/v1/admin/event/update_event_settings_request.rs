//! Request DTO for `PATCH /api/v1/admin/event`.

use chrono::{DateTime, FixedOffset};
use serde::Deserialize;
use validator::Validate;

/// Partial update / initial creation payload for singleton `event_settings`.
///
/// On initial creation, `startAt`, `endAt`, and `showcaseReleaseAt` are required;
/// optional fields default to `name = "Defy '27"`, `timezone = "Asia/Kolkata"`,
/// `rulesVersion = "1.0"`, `rulesMarkdown = ""`, `minTeamSize = 4`, and `maxTeamSize = 6`.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateEventSettingsRequest {
    /// Event display name (`1..=120` chars when provided).
    #[validate(length(min = 1, max = 120, message = "Must be between 1 and 120 characters"))]
    pub name: Option<String>,
    /// Display timezone identifier (`1..=64` chars when provided).
    #[validate(length(min = 1, max = 64, message = "Must be between 1 and 64 characters"))]
    pub timezone: Option<String>,
    /// Rules version label (`1..=40` chars when provided).
    #[validate(length(min = 1, max = 40, message = "Must be between 1 and 40 characters"))]
    pub rules_version: Option<String>,
    /// Event rules in Markdown (`<= 50000` chars when provided).
    #[validate(length(max = 50000, message = "Must be at most 50000 characters"))]
    pub rules_markdown: Option<String>,
    /// Timestamp when participant team and submission actions open.
    pub start_at: Option<DateTime<FixedOffset>>,
    /// Hard deadline when participant team and submission actions lock.
    pub end_at: Option<DateTime<FixedOffset>>,
    /// Mandatory timestamp when the public project showcase opens (`>= endAt`).
    pub showcase_release_at: Option<DateTime<FixedOffset>>,
    /// Minimum allowed team size (`1..=20`, defaults to `4`).
    #[validate(range(min = 1, max = 20, message = "Must be between 1 and 20"))]
    pub min_team_size: Option<i32>,
    /// Maximum allowed team size (`1..=20`, defaults to `6`).
    #[validate(range(min = 1, max = 20, message = "Must be between 1 and 20"))]
    pub max_team_size: Option<i32>,
    /// Manual switch controlling whether team and submission writes are open.
    pub submissions_open: Option<bool>,
    /// Manual switch controlling whether the public project showcase is open.
    pub showcase_open: Option<bool>,
}
