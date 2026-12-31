//! Request item representing one sponsor track application inside `PATCH /api/v1/projects/me`.

use serde::Deserialize;
use uuid::Uuid;

/// Input payload for one sponsor track application (incomplete allowed while `DRAFT`).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SponsorApplicationInput {
    /// Target `SPONSOR` track UUID (must be unique within the array).
    pub track_id: Uuid,
    /// Why the team applied and how they integrated the sponsor (`<= 5000` chars).
    #[serde(default)]
    pub integration_explanation: Option<String>,
    /// Code reference HTTPS URLs (`0..=5` while draft, `1..=5` on submit).
    #[serde(default)]
    pub code_reference_urls: Option<Vec<String>>,
    /// Sponsor product rating (`1..=10`).
    #[serde(default)]
    pub feedback_rating: Option<i16>,
    /// Feedback comment / suggestions (`<= 2000` chars).
    #[serde(default)]
    pub feedback_comment: Option<String>,
}
