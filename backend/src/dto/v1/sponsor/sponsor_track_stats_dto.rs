//! Per-track analytics DTO for `GET /api/v1/sponsor/stats`.

use serde::Serialize;
use uuid::Uuid;

/// Submitted applicant and feedback rating summary for one sponsor-owned track.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SponsorTrackStatsDto {
    /// Sponsor track UUID.
    pub track_id: Uuid,
    /// Sponsor track display name.
    pub track_name: String,
    /// Count of `SUBMITTED` projects applying to this track.
    pub submitted_applicant_count: u64,
    /// Count of those applications that include a `feedbackRating` (`1..=10`).
    pub rated_count: u64,
    /// Average `feedbackRating` across rated `SUBMITTED` applicants (`null` if none rated).
    pub average_feedback_rating: Option<f64>,
}
