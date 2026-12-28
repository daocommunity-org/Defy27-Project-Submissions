//! Query parameters for `GET /api/v1/admin/exports/projects`.

use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

use crate::models::enums::ProjectStatus;

/// Filter parameters for downloading the full projects CSV (`OC` / `ADMIN`).
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExportProjectsQuery {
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
}
