//! Handler for `POST /api/v1/admin/projects/{project_id}/reinstate`.

use axum::Json;
use axum::extract::State;
use uuid::Uuid;

use crate::dto::v1::admin::projects::AdminProjectDetailDto;
use crate::dto::v1::common::ReasonRequest;
use crate::errors::AppResult;
use crate::middleware::extractors::{ValidatedJson, ValidatedPath};
use crate::middleware::rbac::AdminUser;
use crate::services::v1::admin::projects::reinstate_project;
use crate::state::AppState;

/// Reinstates a disqualified project with an audited reason (root `ADMIN` only).
pub async fn reinstate_project_handler(
    State(state): State<AppState>,
    AdminUser(auth): AdminUser,
    ValidatedPath(project_id): ValidatedPath<Uuid>,
    ValidatedJson(req): ValidatedJson<ReasonRequest>,
) -> AppResult<Json<AdminProjectDetailDto>> {
    let dto = reinstate_project(&state, &auth, project_id, req).await?;
    Ok(Json(dto))
}
