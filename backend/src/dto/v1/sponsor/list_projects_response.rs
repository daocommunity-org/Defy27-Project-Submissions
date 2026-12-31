//! Paginated response wrapper for `GET /api/v1/sponsor/projects`.

use serde::Serialize;

use crate::dto::v1::common::PaginationDto;
use crate::dto::v1::sponsor::SponsorProjectSummaryDto;

/// Paginated list of submitted projects returned to an authenticated `SPONSOR`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListSponsorProjectsResponse {
    /// Page items.
    pub items: Vec<SponsorProjectSummaryDto>,
    /// Pagination metadata.
    pub pagination: PaginationDto,
}
