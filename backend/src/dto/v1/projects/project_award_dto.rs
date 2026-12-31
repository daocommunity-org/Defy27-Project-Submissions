//! Awarded prize tag DTO displayed on winning projects across sponsor, admin, and showcase views.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

use crate::models::enums::TrackKind;

/// Public winner badge linking a project to a specific track prize.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectAwardDto {
    /// Award assignment UUID (`project_awards.id`).
    pub award_id: Uuid,
    /// Prize tier UUID (`track_prizes.id`).
    pub prize_id: Uuid,
    /// Parent track UUID.
    pub track_id: Uuid,
    /// Parent track display name.
    pub track_name: String,
    /// Track category (`MAIN` or `SPONSOR`).
    pub track_kind: TrackKind,
    /// Sponsor organization UUID if the parent track is sponsor-backed.
    pub sponsor_id: Option<Uuid>,
    /// Sponsor organization name if the parent track is sponsor-backed.
    pub sponsor_name: Option<String>,
    /// Prize tier name (e.g. `"1st Place"`).
    pub prize_name: String,
    /// Free-form prize value (e.g. `"$5,000"`, `"$2,000 credits"`).
    pub prize: String,
    /// Timestamp when the award was assigned.
    pub awarded_at: DateTime<FixedOffset>,
}
