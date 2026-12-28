//! Query parameters for `GET /api/v1/sponsor/projects`.

use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

fn default_page() -> u64 {
    1
}

fn default_limit() -> u64 {
    25
}

/// Paginated, filterable query parameters for the Sponsor Portal project listing.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ListSponsorProjectsQuery {
    /// When `true`, returns only projects that applied to this sponsor's tracks; when `false`, only those that did not.
    pub applied_to_us: Option<bool>,
    /// Optional filter to one of the caller sponsor's own `SPONSOR` tracks (`403` for other sponsors' tracks).
    pub track_id: Option<Uuid>,
    /// Optional `MAIN` track UUID filter.
    pub main_track_id: Option<Uuid>,
    /// Optional case-insensitive blockchain name filter (`<= 60` chars).
    #[validate(length(max = 60, message = "Must be at most 60 characters"))]
    pub chain: Option<String>,
    /// Optional search substring across project name, tagline, slug, and team name (`<= 200` chars).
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
