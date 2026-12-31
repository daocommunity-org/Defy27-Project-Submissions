//! Request DTO for `PATCH /api/v1/teams/{team_id}`.

use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

/// Leader update payload to rename a team, rotate its join code, and/or transfer leadership.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateTeamRequest {
    /// Optional new trimmed team name (`1..=80` chars).
    #[validate(length(min = 1, max = 80, message = "Must be between 1 and 80 characters"))]
    pub name: Option<String>,
    /// Set to `true` to generate a fresh join code and invalidate the old one.
    pub rotate_join_code: Option<bool>,
    /// Optional existing member user ID to transfer team leadership to.
    pub leader_id: Option<Uuid>,
}
