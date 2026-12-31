//! Per-track submitted project count DTO for `GET /api/v1/admin/stats`.

use serde::Serialize;
use uuid::Uuid;

use crate::models::enums::TrackKind;

/// Submitted project count for one hackathon track.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackProjectCountDto {
    /// Track UUID.
    pub track_id: Uuid,
    /// Track display name.
    pub track_name: String,
    /// Track category (`MAIN` or `SPONSOR`).
    pub track_kind: TrackKind,
    /// Number of `SUBMITTED` projects targeting this track.
    pub submitted_count: u64,
}
