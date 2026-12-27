//! Disbands a team (team leader only, cascades all memberships).

use chrono::Utc;
use sea_orm::TransactionTrait;
use serde_json::json;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::repositories::teams as teams_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::services::common::event::assert_event_window_open;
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
    Ok(())
}
