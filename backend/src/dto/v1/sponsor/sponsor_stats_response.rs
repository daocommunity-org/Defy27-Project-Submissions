//! Response DTO for `GET /api/v1/sponsor/stats`.

use serde::Serialize;

use crate::dto::v1::sponsor::SponsorTrackStatsDto;

/// Summary analytics scoped strictly to the authenticated sponsor organization.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SponsorStatsResponse {
    /// Total `SUBMITTED` projects across the entire hackathon.
    pub total_submitted_projects: u64,
    /// Distinct `SUBMITTED` projects that applied to at least one track owned by this sponsor.
    pub applied_to_us_count: u64,
    /// Per-track applicant and feedback rating breakdown for this sponsor's tracks.
    pub tracks: Vec<SponsorTrackStatsDto>,
}
