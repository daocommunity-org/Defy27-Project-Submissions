//! Paginated response body for `GET /api/v1/admin/access`.

use serde::Serialize;

use crate::dto::v1::admin::access::AccessEntryDto;
use crate::dto::v1::common::PaginationDto;

/// Paginated list of allowlist entries.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListAccessResponse {
    /// Allowlist entries on the current page.
    pub items: Vec<AccessEntryDto>,
    /// Pagination metadata.
    pub pagination: PaginationDto,
}
