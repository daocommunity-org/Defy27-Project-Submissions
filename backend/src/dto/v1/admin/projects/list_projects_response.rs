//! Paginated response wrapper for `GET /api/v1/admin/projects`.

use serde::Serialize;

use crate::dto::v1::admin::projects::AdminProjectSummaryDto;
use crate::dto::v1::common::PaginationDto;

/// Paginated list of projects across all statuses returned to `OC` and root `ADMIN`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListAdminProjectsResponse {
    /// Page items.
    pub items: Vec<AdminProjectSummaryDto>,
    /// Pagination metadata.
    pub pagination: PaginationDto,
}
