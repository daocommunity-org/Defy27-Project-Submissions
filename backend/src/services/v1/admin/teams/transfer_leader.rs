//! Emergency root `ADMIN` team leadership transfer service.

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::admin::teams::{AdminTeamDto, AdminTransferLeaderRequest};
use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::models::teams;
use crate::repositories::auth as auth_repo;
use crate::repositories::teams as teams_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::services::v1::admin::teams::get_admin_team_with_conn;
use crate::state::AppState;
use crate::utils::validation::validate_reason;

/// Force-transfers team leadership to an existing active member (root `ADMIN` only, bypasses event window).
///
/// Lock ordering: `admin_login_allowlist` (via `reverify_actor_role`) -> `teams` -> target `allowlist`
/// (`FOR UPDATE`), preventing TOCTOU races with concurrent `OC` revocations without deadlocking.
pub async fn admin_transfer_team_leader(
    state: &AppState,
    auth: &AuthContext,
    team_id: Uuid,
    req: AdminTransferLeaderRequest,
) -> AppResult<AdminTeamDto> {
    let reason = validate_reason(&req.reason)?;
    let txn = state.db.begin().await?;

    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;

    let team = teams_repo::find_team_by_id_for_update(&txn, team_id)
        .await?
        .ok_or_else(|| AppError::NotFound("team not found".to_string()))?;

    if req.new_leader_id == team.leader_id {
        return Err(AppError::Conflict(
            "selected member is already the team leader".to_string(),
        ));
    }

    let membership = teams_repo::find_member_by_user_id(&txn, req.new_leader_id).await?;
    if !membership.is_some_and(|m| m.team_id == team.id) {
        return Err(AppError::ValidationFailed {
            message: "Target user is not a member of this team".to_string(),
            fields: vec![FieldError {
                path: "newLeaderId".to_string(),
                code: "not_member".to_string(),
                message: "Must belong to this team".to_string(),
            }],
        });
    }

    let target_user = auth_repo::find_user_by_id(&txn, req.new_leader_id)
        .await?
        .ok_or_else(|| AppError::NotFound("user not found".to_string()))?;
    if target_user.disabled_at.is_some() {
        return Err(AppError::Conflict(
            "cannot transfer leadership to a disabled user".to_string(),
        ));
    }

    let active_entry =
        auth_repo::find_active_allowlist_by_user_id_for_update(&txn, req.new_leader_id).await?;
    if active_entry.is_none_or(|e| e.role != PlatformRole::Participant) {
        return Err(AppError::Conflict(
            "target user must hold an active PARTICIPANT allowlist entry".to_string(),
        ));
    }

    let now = Utc::now().fixed_offset();
    let previous_leader_id = team.leader_id;
    let mut active: teams::ActiveModel = team.into();
    active.leader_id = Set(req.new_leader_id);
    active.updated_at = Set(now);
    active.updated_by = Set(Some(auth.user.id));
    teams_repo::update_team(&txn, active).await?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "ADMIN_TEAM_LEADER_TRANSFERRED",
        "team",
        Some(team_id),
        Some(reason),
        json!({
            "previousLeaderId": previous_leader_id,
            "newLeaderId": req.new_leader_id,
        }),
    )
    .await?;

    let detail = get_admin_team_with_conn(&txn, team_id).await?;
    txn.commit().await?;
    Ok(detail)
}
