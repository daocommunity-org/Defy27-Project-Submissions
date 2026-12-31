//! Handler for `GET /api/v1/sponsor/projects/{project_id}`.

use axum::Json;
use axum::extract::State;
use uuid::Uuid;

use crate::dto::v1::sponsor::SponsorProjectDetailDto;
use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedPath;
use crate::middleware::rbac::SponsorUser;
use crate::services::v1::sponsor::get_sponsor_project;
use crate::state::AppState;

/// Returns full detail for a submitted project with applications scoped strictly to the caller's sponsor org.
pub async fn get_sponsor_project_handler(
    State(state): State<AppState>,
    sponsor: SponsorUser,
    ValidatedPath(project_id): ValidatedPath<Uuid>,
) -> AppResult<Json<SponsorProjectDetailDto>> {
    let dto = get_sponsor_project(&state, sponsor.sponsor_id, project_id).await?;
    Ok(Json(dto))
}
