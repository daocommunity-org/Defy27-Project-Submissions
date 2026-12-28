//! Validated sponsor track application payload ready for persistence.

use uuid::Uuid;

/// Normalized sponsor application ready to upsert into `project_sponsor_applications`.
pub struct NormalizedSponsorApp {
    /// Target `SPONSOR` track UUID.
    pub track_id: Uuid,
    /// Optional trimmed explanation (`<= 5000` chars).
    pub integration_explanation: Option<String>,
    /// Validated deduplicated HTTPS code reference URLs (`0..=5`).
    pub code_reference_urls: Vec<String>,
    /// Optional rating (`1..=10`).
    pub feedback_rating: Option<i16>,
    /// Optional trimmed feedback comment (`<= 2000` chars).
    pub feedback_comment: Option<String>,
}
