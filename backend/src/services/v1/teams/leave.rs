//! Removes the authenticated participant from their current team.

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::{PlatformRole, ProjectStatus};
use crate::models::teams;
use crate::repositories::projects as projects_repo;
use crate::repositories::teams as teams_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::services::common::event::assert_event_window_open;
use crate::state::AppState;

/// Leaves the caller's current team inside the open event window.
///
/// - Non-leader: leaves immediately and records `TEAM_MEMBER_LEFT`.
/// - Leader with other members: fails with `409 CONFLICT` (must transfer leadership first).
/// - Solo leader: disbands the team and records `TEAM_DISBANDED`.
pub async fn leave_team(state: &AppState, auth: &AuthContext) -> AppResult<()> {
    let txn = state.db.begin().await?;
    reverify_actor_role(&txn, auth, &[PlatformRole::Participant]).await?;
    let now = Utc::now().fixed_offset();
    let _settings = assert_event_window_open(&txn, now).await?;

    let membership = teams_repo::find_member_by_user_id(&txn, auth.user.id)
        .await?
        .ok_or_else(|| AppError::NotFound("you are not a member of any team".to_string()))?;

    let team = teams_repo::find_team_by_id_for_update(&txn, membership.team_id)
        .await?
        .ok_or_else(|| AppError::NotFound("you are not a member of any team".to_string()))?;

    // Re-verify membership after locking the team so concurrently kicked members get 404, not 409.
    let current_member = teams_repo::find_member_by_user_id(&txn, auth.user.id).await?;
    if !current_member.is_some_and(|m| m.team_id == team.id) {
        return Err(AppError::NotFound(
            "you are not a member of any team".to_string(),
        ));
    }

    let project = projects_repo::find_project_by_team_id_for_update(&txn, team.id).await?;
    let has_submitted_project = project.is_some_and(|p| {
        p.status == ProjectStatus::Submitted
            || (p.status == ProjectStatus::Disqualified && p.submitted_at.is_some())
    });
    if has_submitted_project {
        return Err(AppError::Conflict(
            "cannot leave or disband a team after its project has been submitted".to_string(),
        ));
    }
    let count = teams_repo::count_team_members(&txn, team.id).await?;
    if team.leader_id == auth.user.id {
        if count > 1 {
            return Err(AppError::Conflict(
                "transfer leadership before leaving team".to_string(),
            ));
        }

        teams_repo::delete_team(&txn, team.id).await?;
        record_audit(
            &txn,
            Some(auth.user.id),
            "TEAM_DISBANDED",
            "teams",
            Some(team.id),
            None,
            json!({ "name": &team.name, "reason": "solo_leader_left" }),
        )
        .await?;
    } else {
        let deleted = teams_repo::delete_team_member(&txn, team.id, auth.user.id).await?;
        if deleted == 0 {
            return Err(AppError::NotFound(
                "you are not a member of any team".to_string(),
            ));
        }
        let mut active: teams::ActiveModel = team.clone().into();
        active.updated_at = Set(now);
        active.updated_by = Set(Some(auth.user.id));
        teams_repo::update_team(&txn, active).await?;

        record_audit(
            &txn,
            Some(auth.user.id),
            "TEAM_MEMBER_LEFT",
            "teams",
            Some(team.id),
            None,
            json!({ "memberId": auth.user.id }),
        )
        .await?;
    }

    txn.commit().await?;
    Ok(())
}
