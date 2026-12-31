//! Public sponsor track summary embedded in `GET /api/v1/sponsors/{sponsor_id}`.

use serde::Serialize;
use uuid::Uuid;

use crate::dto::v1::tracks::TrackPrizeDto;

/// Sponsor-backed track and its prizes shown on a sponsor's public detail page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicSponsorTrackDto {
    /// Track UUID.
    pub id: Uuid,
    /// Track display name.
    pub name: String,
    /// Optional track description.
    pub description: Option<String>,
    /// Display order (ascending).
    pub display_order: i32,
    /// Prize tiers under this track.
    pub prizes: Vec<TrackPrizeDto>,
}
