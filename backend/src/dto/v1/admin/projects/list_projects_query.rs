//! Query parameters for `GET /api/v1/admin/projects`.

use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

use crate::models::enums::ProjectStatus;

fn default_page() -> u64 {
    1
}

fn default_limit() -> u64 {
    25
}

/// Paginated, filterable query parameters for `OC` and root `ADMIN` project listings.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ListAdminProjectsQuery {
    /// Optional status filter (`DRAFT`, `SUBMITTED`, or `DISQUALIFIED`).
    pub status: Option<ProjectStatus>,
    /// Optional `MAIN` track UUID filter.
    pub main_track_id: Option<Uuid>,
    /// Optional `SPONSOR` track UUID filter.
    pub sponsor_track_id: Option<Uuid>,
    /// Optional case-insensitive blockchain name filter (`<= 60` chars).
    #[validate(length(max = 60, message = "Must be at most 60 characters"))]
    pub chain: Option<String>,
    /// Optional filter matching projects with (`true`) or without (`false`) assigned awards.
    pub has_awards: Option<bool>,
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
