//! Shared pagination metadata DTO for list endpoints.

use serde::Serialize;

/// Standard offset-pagination metadata returned by list endpoints.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaginationDto {
    /// Current 1-based page number.
    pub page: u64,
    /// Items per page.
    pub limit: u64,
    /// Total number of matching items.
    pub total_items: u64,
    /// Total number of pages.
    pub total_pages: u64,
    /// Whether another page follows the current one.
    pub has_next: bool,
    /// Whether a previous page exists.
    pub has_previous: bool,
}

impl PaginationDto {
    /// Computes pagination metadata from `page`, `limit`, and `total_items`.
    pub fn new(page: u64, limit: u64, total_items: u64) -> Self {
        let total_pages = if total_items == 0 {
            0
        } else {
            total_items.div_ceil(limit)
        };
        let has_next = page < total_pages;
        let has_previous = page > 1 && total_pages > 0;
        Self {
            page,
            limit,
            total_items,
            total_pages,
            has_next,
            has_previous,
        }
    }
}
