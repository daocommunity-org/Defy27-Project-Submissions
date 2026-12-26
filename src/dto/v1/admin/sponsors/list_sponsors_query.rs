//! Query parameters for `GET /api/v1/admin/sponsors`.

use serde::Deserialize;

fn default_page() -> u64 {
    1
}

fn default_limit() -> u64 {
    25
}

/// Query string filters for listing sponsor organizations.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ListSponsorsQuery {
    /// Optional case-insensitive name substring filter.
    pub q: Option<String>,
    /// 1-based page number (defaults to `1`).
    #[serde(default = "default_page")]
    pub page: u64,
    /// Items per page, `1..=100` (defaults to `25`).
    #[serde(default = "default_limit")]
    pub limit: u64,
}
