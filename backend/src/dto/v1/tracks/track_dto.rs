//! Response DTO for a hackathon track including nested prizes and optional sponsor.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

use crate::dto::v1::tracks::{TrackPrizeDto, TrackSponsorDto};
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
    /// Optional description.
    pub description: Option<String>,
    /// Sort order ascending.
    pub display_order: i32,
    /// Ordered prizes belonging to this track.
    pub prizes: Vec<TrackPrizeDto>,
    /// Creation timestamp.
    pub created_at: DateTime<FixedOffset>,
    /// Last update timestamp.
    pub updated_at: DateTime<FixedOffset>,
}
