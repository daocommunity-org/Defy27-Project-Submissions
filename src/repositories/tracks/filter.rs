//! Filter and pagination options for listing tracks.

use uuid::Uuid;

use crate::models::enums::TrackKind;

/// Filter parameters for paginated `GET /api/v1/tracks` queries.
#[derive(Debug, Clone)]
pub struct TrackListFilter {
    /// Optional track category (`MAIN` or `SPONSOR`).
    pub kind: Option<TrackKind>,
    /// Optional sponsor organization UUID filter.
    pub sponsor_id: Option<Uuid>,
    /// Optional case-insensitive search term matching track, sponsor, or prize text.
    pub q: Option<String>,
    /// 1-based page number.
    pub page: u64,
    /// Items per page (`1..=100`).
    pub limit: u64,
}
