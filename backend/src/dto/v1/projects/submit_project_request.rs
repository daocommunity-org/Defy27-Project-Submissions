//! Request body for `POST /api/v1/projects/me/submit`.

use serde::Deserialize;
use validator::Validate;

/// Finalizes the team's draft project using optimistic concurrency locking.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SubmitProjectRequest {
    /// Optimistic concurrency revision read from the latest `GET`/`PATCH` response.
    #[validate(range(min = 0, message = "Must be at least 0"))]
    pub expected_revision: i32,
}
