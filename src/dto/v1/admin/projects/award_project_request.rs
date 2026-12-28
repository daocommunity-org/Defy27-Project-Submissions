//! Request payload for assigning a winner prize tag to a project.

use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

/// Body for `POST /api/v1/admin/projects/{project_id}/awards`.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AwardProjectRequest {
    /// Existing prize UUID (`track_prizes.id`) to award to the project.
    pub prize_id: Uuid,
}
