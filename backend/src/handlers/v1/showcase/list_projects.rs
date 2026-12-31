//! Handler for `GET /api/v1/showcase/projects`.

use axum::Json;
use axum::extract::State;

use crate::dto::v1::showcase::{ListShowcaseProjectsQuery, ListShowcaseProjectsResponse};
use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedQuery;
use crate::services::v1::showcase::list_showcase_projects;
use crate::state::AppState;

/// Lists submitted projects for the public showcase once released.
pub async fn list_showcase_projects_handler(
    State(state): State<AppState>,
    ValidatedQuery(query): ValidatedQuery<ListShowcaseProjectsQuery>,
) -> AppResult<Json<ListShowcaseProjectsResponse>> {
    let response = list_showcase_projects(&state, query).await?;
    Ok(Json(response))
}
