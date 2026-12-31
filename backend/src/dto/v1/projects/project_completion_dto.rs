//! Submission readiness checklist returned alongside project details.

use serde::Serialize;

/// Indicates whether the project passes all required-on-submit field checks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectCompletionDto {
    /// `true` when every required project and sponsor-application field is complete.
    pub ready_to_submit: bool,
    /// Field paths still missing or incomplete before submission.
    pub missing_fields: Vec<String>,
}
