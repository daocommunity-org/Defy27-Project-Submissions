//! Request DTO for `POST /api/v1/teams`.

use serde::Deserialize;
use validator::Validate;

/// Payload to create a new hackathon team.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateTeamRequest {
    /// Unique trimmed display name (`1..=80` chars).
    #[validate(length(min = 1, max = 80, message = "Must be between 1 and 80 characters"))]
    pub name: String,
}
