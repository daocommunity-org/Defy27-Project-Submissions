//! Paginated response wrapper for `GET /api/v1/showcase/projects`.

use serde::Serialize;

use crate::dto::v1::common::PaginationDto;
use crate::dto::v1::showcase::ShowcaseProjectSummaryDto;

/// Paginated list of submitted projects returned by the public showcase API.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListShowcaseProjectsResponse {
    /// Page items.
    pub items: Vec<ShowcaseProjectSummaryDto>,
    /// Pagination metadata.
    pub pagination: PaginationDto,
}
