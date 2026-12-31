//! Paginated response body for `GET /api/v1/tracks`.

use serde::Serialize;

use crate::dto::v1::common::PaginationDto;
use crate::dto::v1::tracks::TrackDto;

/// Paginated list of tracks with nested prizes.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListTracksResponse {
    /// Page items.
    pub items: Vec<TrackDto>,
    /// Pagination metadata.
    pub pagination: PaginationDto,
}
