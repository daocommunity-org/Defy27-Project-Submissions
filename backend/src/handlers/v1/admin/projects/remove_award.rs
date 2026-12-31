//! Handler for `DELETE /api/v1/admin/projects/{project_id}/awards/{prize_id}`.

use axum::extract::State;
use axum::http::StatusCode;
use uuid::Uuid;

use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedPath;
use crate::middleware::rbac::AdminUser;
use crate::services::v1::admin::projects::remove_project_award;
use crate::state::AppState;

/// Removes a prize winner tag from a project (root `ADMIN` only).
pub async fn remove_project_award_handler(
    State(state): State<AppState>,
    AdminUser(auth): AdminUser,
    ValidatedPath((project_id, prize_id)): ValidatedPath<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    remove_project_award(&state, &auth, project_id, prize_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
