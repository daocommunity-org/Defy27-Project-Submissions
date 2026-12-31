//! Project and award statistics DTO for `GET /api/v1/admin/stats`.

use serde::Serialize;

use crate::dto::v1::admin::stats::TrackProjectCountDto;

/// Aggregate project counts across lifecycle statuses, awards, and tracks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectStatsDto {
    /// Number of `DRAFT` projects.
    pub draft: u64,
    /// Number of `SUBMITTED` projects.
    pub submitted: u64,
    /// Number of `DISQUALIFIED` projects.
    pub disqualified: u64,
    /// Total assigned winner awards (`project_awards`), including preserved awards on disqualified projects.
    pub total_awards: u64,
    /// Per-track breakdown of `SUBMITTED` projects.
    pub by_track: Vec<TrackProjectCountDto>,
}
