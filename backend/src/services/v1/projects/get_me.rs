//! Fetches the authenticated participant's team project (`GET /api/v1/projects/me`).

use crate::dto::v1::projects::ProjectDetailDto;
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::repositories::projects as projects_repo;
use crate::repositories::teams as teams_repo;
use crate::services::v1::projects::build_project_detail;
use crate::state::AppState;

/// Returns the caller's team project and completion checklist (works even after `endAt`).
pub async fn get_my_project(state: &AppState, auth: &AuthContext) -> AppResult<ProjectDetailDto> {
    let membership = teams_repo::find_member_by_user_id(&state.db, auth.user.id)
        .await?
        .ok_or_else(|| AppError::NotFound("project not found".to_string()))?;

    let project = projects_repo::find_project_by_team_id(&state.db, membership.team_id)
        .await?
        .ok_or_else(|| AppError::NotFound("project not found".to_string()))?;

    let apps = projects_repo::list_project_sponsor_applications(&state.db, project.id).await?;
    Ok(build_project_detail(project, apps))
}
