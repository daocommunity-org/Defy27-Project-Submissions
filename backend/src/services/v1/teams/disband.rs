//! Disbands a team (team leader only, cascades all memberships).

use chrono::Utc;
use sea_orm::TransactionTrait;
use serde_json::json;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::{PlatformRole, ProjectStatus};
use crate::repositories::projects as projects_repo;
use crate::repositories::teams as teams_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::services::common::event::assert_event_window_open;
use crate::services::common::storage::delete_unreferenced_urls;
use crate::services::v1::projects::collect_all_project_media_urls;
use crate::state::AppState;

/// Disbands `team_id` and removes all memberships while the event window is open.
pub async fn disband_team(state: &AppState, auth: &AuthContext, team_id: Uuid) -> AppResult<()> {
    let txn = state.db.begin().await?;
    reverify_actor_role(&txn, auth, &[PlatformRole::Participant]).await?;
    let now = Utc::now().fixed_offset();
    assert_event_window_open(&txn, now).await?;

    let team = teams_repo::find_team_by_id_for_update(&txn, team_id)
        .await?
        .ok_or_else(|| AppError::NotFound("team not found".to_string()))?;

    if team.leader_id != auth.user.id {
        return Err(AppError::Forbidden(
            "only the team leader can disband this team".to_string(),
        ));
    }

    let project = projects_repo::find_project_by_team_id_for_update(&txn, team.id).await?;
    if project.as_ref().is_some_and(|p| {
        p.status == ProjectStatus::Submitted
            || (p.status == ProjectStatus::Disqualified && p.submitted_at.is_some())
    }) {
        return Err(AppError::Conflict(
            "cannot disband a team after its project has been submitted".to_string(),
        ));
    }
    let old_media_urls = project
        .as_ref()
        .map(collect_all_project_media_urls)
        .unwrap_or_default();

    let member_count = teams_repo::count_team_members(&txn, team.id).await?;
    teams_repo::delete_team(&txn, team.id).await?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "TEAM_DISBANDED",
        "teams",
        Some(team.id),
        None,
        json!({ "name": &team.name, "memberCount": member_count }),
    )
    .await?;

    txn.commit().await?;
    if !old_media_urls.is_empty() {
        delete_unreferenced_urls(state, old_media_urls, &[]).await;
    }
    Ok(())
}
