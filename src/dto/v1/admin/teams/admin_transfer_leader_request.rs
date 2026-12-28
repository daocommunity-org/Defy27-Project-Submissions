//! Request payload for emergency root `ADMIN` team leadership transfer.

use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

/// Body for `POST /api/v1/admin/teams/{team_id}/transfer-leader`.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AdminTransferLeaderRequest {
    /// Existing active team member who will become the new team leader.
    pub new_leader_id: Uuid,
    /// Audited operator reason (`1..=500` chars after trimming).
    #[validate(length(min = 1, max = 500, message = "Must be between 1 and 500 characters"))]
    pub reason: String,
}
