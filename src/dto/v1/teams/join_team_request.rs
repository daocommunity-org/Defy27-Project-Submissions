//! Request DTO for `POST /api/v1/teams/join`.

use serde::Deserialize;
use validator::Validate;

/// Payload to join an existing team via its join code.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct JoinTeamRequest {
    /// Case-insensitive team join code (`1..=32` chars).
    #[validate(length(min = 1, max = 32, message = "Must be between 1 and 32 characters"))]
    pub join_code: String,
}
