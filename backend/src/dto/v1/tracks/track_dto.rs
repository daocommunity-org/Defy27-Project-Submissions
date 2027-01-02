//! Response DTO for a hackathon track including nested prizes and optional sponsor.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

use crate::dto::v1::tracks::{TrackPrizeDto, TrackResourceDto, TrackSponsorDto};
use crate::models::enums::TrackKind;

/// Public-safe track representation returned by `/api/v1/tracks` and admin track writes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackDto {
    /// Track UUID.
    pub id: Uuid,
    /// Track name.
    pub name: String,
    /// Track category (`MAIN` or `SPONSOR`).
    pub kind: TrackKind,
    /// Sponsor organization summary when `kind == TrackKind::Sponsor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sponsor: Option<TrackSponsorDto>,
    /// Optional description (Markdown, up to 10,000 chars).
    pub description: Option<String>,
    /// Bullet list of qualification requirements for this track.
    pub qualification_requirements: Vec<String>,
    /// Bullet list of bonus / extra-points criteria for this track.
    pub extra_points: Vec<String>,
    /// Helpful links and resources for builders entering this track.
    pub resources: Vec<TrackResourceDto>,
    /// Sort order ascending.
    pub display_order: i32,
    /// Ordered prizes belonging to this track.
    pub prizes: Vec<TrackPrizeDto>,
    /// Creation timestamp.
    pub created_at: DateTime<FixedOffset>,
    /// Last update timestamp.
    pub updated_at: DateTime<FixedOffset>,
}
