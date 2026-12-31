//! Lists sponsor organizations with optional search and offset pagination.

use crate::dto::v1::admin::sponsors::{ListSponsorsQuery, ListSponsorsResponse, SponsorDto};
use crate::dto::v1::common::PaginationDto;
use crate::errors::AppResult;
use crate::repositories::sponsors::{self as sponsors_repo, SponsorFilter};
use crate::state::AppState;
use crate::utils::validation::validate_pagination;

/// Returns a paginated list of sponsor organizations (`OC` and `ADMIN` read access).
pub async fn list_sponsors(
    state: &AppState,
    query: ListSponsorsQuery,
) -> AppResult<ListSponsorsResponse> {
    validate_pagination(query.page, query.limit)?;

    let (items, total) = sponsors_repo::list_sponsors(
        &state.db,
        &SponsorFilter {
            q: query.q,
            page: query.page,
            limit: query.limit,
        },
    )
    .await?;

    Ok(ListSponsorsResponse {
        items: items.into_iter().map(SponsorDto::from).collect(),
        pagination: PaginationDto::new(query.page, query.limit, total),
    })
}
