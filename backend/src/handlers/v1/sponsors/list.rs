//! Handler for public `GET /api/v1/sponsors`.

use axum::Json;
use axum::extract::State;

use crate::dto::v1::sponsors::{ListPublicSponsorsQuery, ListPublicSponsorsResponse};
use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedQuery;
use crate::services::v1::sponsors::list_public_sponsors;
use crate::state::AppState;

/// Lists sponsor organizations for landing/showcase pages.
pub async fn list_public_sponsors_handler(
    State(state): State<AppState>,
    ValidatedQuery(query): ValidatedQuery<ListPublicSponsorsQuery>,
) -> AppResult<Json<ListPublicSponsorsResponse>> {
    let response = list_public_sponsors(&state, query).await?;
    Ok(Json(response))
}
