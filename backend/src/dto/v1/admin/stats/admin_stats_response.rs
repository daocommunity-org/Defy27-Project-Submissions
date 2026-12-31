//! Response body for `GET /api/v1/admin/stats`.

use serde::Serialize;

use crate::dto::v1::admin::stats::{AllowlistStatsDto, ProjectStatsDto, TeamStatsDto};

/// Live organizer dashboard overview counts for `OC` and root `ADMIN`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminStatsResponse {
    /// Allowlist counts (excludes `OC` rows when caller is `OC`).
    pub allowlist: AllowlistStatsDto,
    /// Team and membership counts.
    pub teams: TeamStatsDto,
    /// Project, award, and per-track counts.
    pub projects: ProjectStatsDto,
}
