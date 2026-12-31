//! Handler for `POST /api/v1/admin/projects/{project_id}/disqualify`.

use axum::Json;
use axum::extract::State;
use uuid::Uuid;

use crate::dto::v1::admin::projects::AdminProjectDetailDto;
use crate::dto::v1::common::ReasonRequest;
use crate::errors::AppResult;
use crate::middleware::extractors::{ValidatedJson, ValidatedPath};
use crate::middleware::rbac::AdminUser;
use crate::services::v1::admin::projects::disqualify_project;
use crate::state::AppState;

/// Disqualifies a project with an audited reason (root `ADMIN` only).
pub async fn disqualify_project_handler(
    State(state): State<AppState>,
    AdminUser(auth): AdminUser,
    ValidatedPath(project_id): ValidatedPath<Uuid>,
    ValidatedJson(req): ValidatedJson<ReasonRequest>,
) -> AppResult<Json<AdminProjectDetailDto>> {
    let dto = disqualify_project(&state, &auth, project_id, req).await?;
    Ok(Json(dto))
}
