//! Filter parameters for paginated project listings across sponsor, admin, and showcase APIs.

use uuid::Uuid;

use crate::models::enums::ProjectStatus;

/// Parameterized filter criteria passed to [`crate::repositories::projects::list_projects()`].
#[derive(Debug, Clone)]
pub struct ProjectListFilter {
    /// Optional status filter (`SUBMITTED` for sponsor/showcase, optional for admin/OC).
    pub status: Option<ProjectStatus>,
    /// Optional `MAIN` track UUID filter.
    pub main_track_id: Option<Uuid>,
    /// Optional `SPONSOR` track UUID filter (matches `project_sponsor_applications.track_id`).
    pub sponsor_track_id: Option<Uuid>,
    /// Optional awarded-track UUID filter (matches `project_awards -> track_prizes.track_id`, safe for public showcase).
    pub awarded_track_id: Option<Uuid>,
    /// Optional filter matching whether the project applied to any track owned by `(sponsor_id, applied)`.
    pub applied_to_sponsor_id: Option<(Uuid, bool)>,
    /// Optional case-insensitive blockchain name filter.
    pub chain: Option<String>,
    /// Optional filter matching whether the project has at least one assigned award.
    pub has_awards: Option<bool>,
    /// Optional case-insensitive search substring across project name, tagline, slug, and team name.
    pub q: Option<String>,
    /// 1-based page number.
    pub page: u64,
    /// Number of items per page.
    pub limit: u64,
}
