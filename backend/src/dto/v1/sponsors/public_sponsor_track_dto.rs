//! Public sponsor track summary embedded in `GET /api/v1/sponsors/{sponsor_id}`.

use serde::Serialize;
use uuid::Uuid;

use crate::dto::v1::tracks::{TrackPrizeDto, TrackResourceDto};

/// Sponsor-backed track and its prizes shown on a sponsor's public detail page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicSponsorTrackDto {
    /// Track UUID.
    pub id: Uuid,
    /// Track display name.
    pub name: String,
    /// Optional track description (Markdown, up to 10,000 chars).
    pub description: Option<String>,
    /// Bullet list of qualification requirements for this track.
    pub qualification_requirements: Vec<String>,
    /// Bullet list of bonus / extra-points criteria for this track.
    pub extra_points: Vec<String>,
    /// Helpful links and resources for builders entering this track.
    pub resources: Vec<TrackResourceDto>,
    /// Display order (ascending).
    pub display_order: i32,
    /// Prize tiers under this track.
    pub prizes: Vec<TrackPrizeDto>,
}
