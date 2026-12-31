//! Query parameters for public `GET /api/v1/sponsors`.

use serde::Deserialize;
use validator::Validate;

fn default_page() -> u64 {
    1
}

fn default_limit() -> u64 {
    25
}

/// Paginated search query for the public sponsor directory.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ListPublicSponsorsQuery {
    /// Optional search substring matching sponsor name (`<= 200` chars).
    #[validate(length(max = 200, message = "Must be at most 200 characters"))]
    pub q: Option<String>,
    /// 1-based page number (defaults to `1`).
    #[validate(range(min = 1, message = "Must be at least 1"))]
    #[serde(default = "default_page")]
    pub page: u64,
    /// Items per page, `1..=100` (defaults to `25`).
    #[validate(range(min = 1, max = 100, message = "Must be between 1 and 100"))]
    #[serde(default = "default_limit")]
    pub limit: u64,
}
