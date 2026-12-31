//! Handler for `GET /api/v1/admin/projects/{project_id}`.

use axum::Json;
use axum::extract::State;
use uuid::Uuid;

use crate::dto::v1::admin::projects::AdminProjectDetailDto;
use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedPath;
use crate::middleware::rbac::OcOrAdminUser;
use crate::services::v1::admin::projects::get_admin_project;
use crate::state::AppState;

/// Returns unrestricted project details for `OC` and root `ADMIN`.
pub async fn get_admin_project_handler(
    State(state): State<AppState>,
    _actor: OcOrAdminUser,
    ValidatedPath(project_id): ValidatedPath<Uuid>,
) -> AppResult<Json<AdminProjectDetailDto>> {
    let dto = get_admin_project(&state, project_id).await?;
    Ok(Json(dto))
}
