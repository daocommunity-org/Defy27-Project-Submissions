//! Filter options for paginated `sponsors` queries.

/// Filter and pagination criteria for [`super::list_sponsors`].
#[derive(Debug, Clone)]
pub struct SponsorFilter {
    /// Optional case-insensitive name substring filter.
    pub q: Option<String>,
    /// 1-based page number.
    pub page: u64,
    /// Items per page (1..=100).
    pub limit: u64,
}
