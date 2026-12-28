//! Handler for `GET /api/v1/showcase/projects/{slug}`.

use axum::Json;
use axum::extract::State;

use crate::dto::v1::showcase::ShowcaseProjectDetailDto;
use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedPath;
use crate::services::v1::showcase::get_showcase_project_by_slug;
use crate::state::AppState;

/// Returns public-safe detail for a submitted project by slug once showcase is released.
pub async fn get_showcase_project_handler(
    State(state): State<AppState>,
    ValidatedPath(slug): ValidatedPath<String>,
) -> AppResult<Json<ShowcaseProjectDetailDto>> {
    let dto = get_showcase_project_by_slug(&state, slug).await?;
    Ok(Json(dto))
}
