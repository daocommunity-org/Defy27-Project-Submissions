//! Paginated response body for `GET /api/v1/admin/sponsors`.

use serde::Serialize;

use crate::dto::v1::admin::sponsors::SponsorDto;
use crate::dto::v1::common::PaginationDto;

/// Paginated list of sponsor organizations.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListSponsorsResponse {
    /// Sponsor organizations on the current page.
    pub items: Vec<SponsorDto>,
    /// Pagination metadata.
    pub pagination: PaginationDto,
}
