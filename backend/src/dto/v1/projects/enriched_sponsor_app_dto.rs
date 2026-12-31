//! Sponsor application DTO enriched with track and sponsor organization names.

use serde::Serialize;
use uuid::Uuid;

/// Sponsor track application with resolved track and sponsor metadata.
///
/// For sponsor portal requests, strictly filtered to the caller's `sponsor_id`.
/// For admin/OC detail views, includes all sponsor applications on the project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EnrichedSponsorApplicationDto {
    /// Application row UUID.
    pub id: Uuid,
    /// Target `SPONSOR` track UUID.
    pub track_id: Uuid,
    /// Target `SPONSOR` track display name.
    pub track_name: String,
    /// Owning sponsor organization UUID.
    pub sponsor_id: Option<Uuid>,
    /// Owning sponsor organization name.
    pub sponsor_name: Option<String>,
    /// Team's explanation of why they applied and how they integrated the sponsor.
    pub integration_explanation: Option<String>,
    /// GitHub / code reference HTTPS URLs.
    pub code_reference_urls: Vec<String>,
    /// Team's rating of the sponsor product (`1..=10`).
    pub feedback_rating: Option<i16>,
    /// Team's feedback comment and suggestions for the sponsor.
    pub feedback_comment: Option<String>,
}
