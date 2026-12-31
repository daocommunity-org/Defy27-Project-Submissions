//! Public paginated sponsor directory service (`GET /api/v1/sponsors`).

use crate::dto::v1::common::PaginationDto;
use crate::dto::v1::sponsors::{
    ListPublicSponsorsQuery, ListPublicSponsorsResponse, PublicSponsorDto,
};
use crate::errors::{AppError, AppResult, FieldError};
use crate::repositories::sponsors::{self as sponsors_repo, SponsorFilter};
use crate::state::AppState;
use crate::utils::validation::validate_pagination;

/// Lists sponsor organizations publicly without exposing internal audit actor IDs.
pub async fn list_public_sponsors(
    state: &AppState,
    query: ListPublicSponsorsQuery,
) -> AppResult<ListPublicSponsorsResponse> {
    validate_pagination(query.page, query.limit)?;
    if query.q.as_deref().is_some_and(|s| s.contains('\0')) {
        return Err(AppError::ValidationFailed {
            message: "Invalid search query".to_string(),
            fields: vec![FieldError {
                path: "q".to_string(),
                code: "invalid_char".to_string(),
                message: "Must not contain NUL bytes".to_string(),
            }],
        });
    }

    let (items, total) = sponsors_repo::list_sponsors(
        &state.db,
        &SponsorFilter {
            q: query.q,
            page: query.page,
            limit: query.limit,
        },
    )
    .await?;

    Ok(ListPublicSponsorsResponse {
        items: items.into_iter().map(PublicSponsorDto::from).collect(),
        pagination: PaginationDto::new(query.page, query.limit, total),
    })
}
