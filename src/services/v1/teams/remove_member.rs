//! Removes a teammate from a team (team leader only).

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::models::teams;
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

    let now = Utc::now().fixed_offset();
    let txn = state.db.begin().await?;
    reverify_actor_role(&txn, auth, &[PlatformRole::Participant]).await?;
    assert_event_window_open(&txn, now).await?;

    let team = teams_repo::find_team_by_id_for_update(&txn, team_id)
        .await?
        .ok_or_else(|| AppError::NotFound("team not found".to_string()))?;

    if team.leader_id != auth.user.id {
        return Err(AppError::Forbidden(
            "only the team leader can remove members".to_string(),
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
