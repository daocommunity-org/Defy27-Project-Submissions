//! Query parameters for `GET /api/v1/admin/teams`.

use serde::Deserialize;
use validator::Validate;

fn default_page() -> u64 {
    1
}

fn default_limit() -> u64 {
    25
}

/// Paginated, filterable query string parameters for OC/Admin team listings.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ListAdminTeamsQuery {
    /// Optional search substring matching team name, join code, or any member email/display name (`<= 200` chars).
    #[validate(length(max = 200, message = "Must be at most 200 characters"))]
    pub q: Option<String>,
    /// Optional minimum member count filter (`1..=20`, inclusive).
    #[validate(range(min = 1, max = 20, message = "Must be between 1 and 20"))]
    pub min_members: Option<u64>,
    /// Optional maximum member count filter (`1..=20`, inclusive).
    #[validate(range(min = 1, max = 20, message = "Must be between 1 and 20"))]
    pub max_members: Option<u64>,
    /// Optional filter matching teams inside (`true`) or outside (`false`) `[minTeamSize, maxTeamSize]`.
    pub valid_size: Option<bool>,
    /// 1-based page number (defaults to `1`).
    #[validate(range(min = 1, message = "Must be at least 1"))]
    #[serde(default = "default_page")]
    pub page: u64,
    /// Items per page, `1..=100` (defaults to `25`).
    #[validate(range(min = 1, max = 100, message = "Must be between 1 and 100"))]
    #[serde(default = "default_limit")]
    pub limit: u64,
}
