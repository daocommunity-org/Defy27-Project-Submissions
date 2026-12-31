//! Handler for `POST /api/v1/admin/projects/{project_id}/awards`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::dto::v1::admin::projects::AwardProjectRequest;
use crate::errors::AppResult;
use crate::middleware::extractors::{ValidatedJson, ValidatedPath};
use crate::middleware::rbac::AdminUser;
use crate::services::v1::admin::projects::assign_project_award;
use crate::state::AppState;

/// Assigns a prize winner tag to a submitted project (root `ADMIN` only).
pub async fn assign_project_award_handler(
    State(state): State<AppState>,
    AdminUser(auth): AdminUser,
    ValidatedPath(project_id): ValidatedPath<Uuid>,
    ValidatedJson(req): ValidatedJson<AwardProjectRequest>,
) -> AppResult<impl IntoResponse> {
    let award = assign_project_award(&state, &auth, project_id, req).await?;
    Ok((StatusCode::CREATED, Json(award)))
}
