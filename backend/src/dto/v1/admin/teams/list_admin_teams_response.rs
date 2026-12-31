//! Paginated response DTO for `GET /api/v1/admin/teams`.

use serde::Serialize;

use crate::dto::v1::admin::teams::AdminTeamDto;
use crate::dto::v1::common::PaginationDto;

/// Paginated list of full team records returned to `OC` and root `ADMIN`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListAdminTeamsResponse {
    /// Page items with full member profiles, join codes, and audit metadata.
    pub items: Vec<AdminTeamDto>,
    /// Pagination metadata.
    pub pagination: PaginationDto,
}
