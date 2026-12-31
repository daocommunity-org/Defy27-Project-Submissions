//! Query parameters for `GET /api/v1/sponsor/projects/export`.

use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

/// Filter parameters for downloading the sponsor-scoped submitted projects CSV.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExportSponsorProjectsQuery {
    /// When `true`, exports only projects that applied to this sponsor's tracks; when `false`, only those that did not.
    pub applied_to_us: Option<bool>,
    /// Optional filter to one of the caller sponsor's own `SPONSOR` tracks (`403` otherwise).
    pub track_id: Option<Uuid>,
    /// Optional `MAIN` track UUID filter.
    pub main_track_id: Option<Uuid>,
    /// Optional case-insensitive blockchain name filter (`<= 60` chars).
    #[validate(length(max = 60, message = "Must be at most 60 characters"))]
    pub chain: Option<String>,
    /// Optional search substring across project name, tagline, slug, and team name (`<= 200` chars).
    #[validate(length(max = 200, message = "Must be at most 200 characters"))]
    pub q: Option<String>,
}
