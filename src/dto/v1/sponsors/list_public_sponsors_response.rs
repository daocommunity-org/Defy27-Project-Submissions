//! Paginated response wrapper for public `GET /api/v1/sponsors`.

use serde::Serialize;

use crate::dto::v1::common::PaginationDto;
use crate::dto::v1::sponsors::PublicSponsorDto;

/// Paginated list of public sponsor organizations.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListPublicSponsorsResponse {
    /// Page items.
    pub items: Vec<PublicSponsorDto>,
    /// Pagination metadata.
    pub pagination: PaginationDto,
}
