//! Persisted sponsor track application response DTO.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Sponsor track application returned inside [`crate::dto::v1::projects::ProjectDetailDto`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SponsorApplicationDto {
    /// Application row UUID.
    pub id: Uuid,
    /// Target `SPONSOR` track UUID.
    pub track_id: Uuid,
    /// Why the team applied and how they integrated the sponsor.
    pub integration_explanation: Option<String>,
    /// GitHub/code reference HTTPS URLs (`1..=5` required on submit).
    pub code_reference_urls: Vec<String>,
    /// Team's rating of the sponsor product (`1..=10` required on submit).
    pub feedback_rating: Option<i16>,
    /// Team's feedback comment/suggestions (`1..=2000` chars required on submit).
    pub feedback_comment: Option<String>,
}
