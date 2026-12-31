//! Removes a teammate from a team (team leader only).

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::models::enums::{PlatformRole, ProjectStatus};
use crate::models::teams;
use crate::repositories::projects as projects_repo;
use crate::repositories::teams as teams_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::services::common::event::assert_event_window_open;
use crate::state::AppState;

/// Allows the team leader to remove another member from `team_id` while the event window is open.
pub async fn remove_team_member(
    state: &AppState,
    auth: &AuthContext,
    team_id: Uuid,
    target_user_id: Uuid,
) -> AppResult<()> {
    let txn = state.db.begin().await?;
    reverify_actor_role(&txn, auth, &[PlatformRole::Participant]).await?;
    let now = Utc::now().fixed_offset();
    let settings = assert_event_window_open(&txn, now).await?;

    let team = teams_repo::find_team_by_id_for_update(&txn, team_id)
        .await?
        .ok_or_else(|| AppError::NotFound("team not found".to_string()))?;

    if team.leader_id != auth.user.id {
        return Err(AppError::Forbidden(
            "only the team leader can remove members".to_string(),
        ));
    }

    if target_user_id == auth.user.id {
        return Err(AppError::ValidationFailed {
            message: "Cannot remove yourself via member removal".to_string(),
            fields: vec![FieldError {
                path: "userId".to_string(),
                code: "cannot_remove_self".to_string(),
                message: "Use POST /api/v1/teams/leave to leave the team".to_string(),
            }],
        });
    }

    let target_member = teams_repo::find_member_by_user_id(&txn, target_user_id).await?;
    if !target_member.is_some_and(|m| m.team_id == team.id) {
        return Err(AppError::NotFound(
            "member not found in this team".to_string(),
        ));
    }

    let project = projects_repo::find_project_by_team_id_for_update(&txn, team.id).await?;
    let count = teams_repo::count_team_members(&txn, team.id).await?;
    let has_submitted_project = project.is_some_and(|p| {
        p.status == ProjectStatus::Submitted
            || (p.status == ProjectStatus::Disqualified && p.submitted_at.is_some())
    });

    if has_submitted_project
        && count.saturating_sub(1) < u64::try_from(settings.min_team_size).unwrap_or(1)
    {
        return Err(AppError::Conflict(
            "cannot remove member: remaining members would fall below minTeamSize for a submitted project"
                .to_string(),
        ));
    }

    let deleted = teams_repo::delete_team_member(&txn, team.id, target_user_id).await?;
    if deleted == 0 {
        return Err(AppError::NotFound(
            "member not found in this team".to_string(),
        ));
    }

    let mut active: teams::ActiveModel = team.clone().into();
    active.updated_at = Set(now);
    active.updated_by = Set(Some(auth.user.id));
    teams_repo::update_team(&txn, active).await?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "TEAM_MEMBER_REMOVED",
        "teams",
        Some(team.id),
        None,
        json!({ "removedUserId": target_user_id }),
    )
    .await?;

    txn.commit().await?;
    Ok(())
}
