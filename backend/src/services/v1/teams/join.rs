//! Joins an existing team using its join code inside the open event window.

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;

use crate::dto::v1::teams::{JoinTeamRequest, TeamDetailDto};
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::{PlatformRole, ProjectStatus};
use crate::models::{team_members, teams};
use crate::repositories::projects as projects_repo;
use crate::repositories::teams as teams_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::services::common::event::assert_event_window_open;
use crate::services::v1::teams::build_team_detail;
use crate::state::AppState;
use crate::utils::db::is_unique_violation;
use crate::utils::validation::validate_trimmed_required;

/// Adds the authenticated participant to the team matching `req.join_code` (case-insensitive),
/// enforcing the event window, 1-team-per-user, and `max_team_size` under `FOR UPDATE` locking.
pub async fn join_team(
    state: &AppState,
    auth: &AuthContext,
    req: JoinTeamRequest,
) -> AppResult<TeamDetailDto> {
    let mut fields = Vec::new();
    let code = validate_trimmed_required(Some(req.join_code), "joinCode", 32, &mut fields);
    let normalized_code = match (code, fields.is_empty()) {
        (Some(c), true) => c.to_uppercase(),
        _ => {
            return Err(AppError::ValidationFailed {
                message: "Invalid join code".to_string(),
                fields,
            });
        }
    };

    let txn = state.db.begin().await?;
    reverify_actor_role(&txn, auth, &[PlatformRole::Participant]).await?;
    let now = Utc::now().fixed_offset();
    let settings = assert_event_window_open(&txn, now).await?;

    if teams_repo::find_member_by_user_id(&txn, auth.user.id)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(
            "you are already a member of a team".to_string(),
        ));
    }

    let team = teams_repo::find_team_by_join_code_for_update(&txn, &normalized_code)
        .await?
        .ok_or_else(|| AppError::NotFound("invalid team join code".to_string()))?;

    let project = projects_repo::find_project_by_team_id_for_update(&txn, team.id).await?;
    if project.is_some_and(|p| {
        p.status == ProjectStatus::Submitted
            || (p.status == ProjectStatus::Disqualified && p.submitted_at.is_some())
    }) {
        return Err(AppError::Conflict(
            "cannot join a team after its project has been submitted".to_string(),
        ));
    }

    let current_count = teams_repo::count_team_members(&txn, team.id).await?;
    if current_count >= u64::try_from(settings.max_team_size).unwrap_or(u64::MAX) {
        return Err(AppError::Conflict("team is full".to_string()));
    }

    teams_repo::insert_team_member(
        &txn,
        team_members::ActiveModel {
            team_id: Set(team.id),
            user_id: Set(auth.user.id),
            joined_at: Set(now),
            created_at: Set(now),
            created_by: Set(auth.user.id),
            updated_at: Set(now),
            updated_by: Set(None),
        },
    )
    .await
    .map_err(|err| {
        if is_unique_violation(&err) {
            AppError::Conflict("you are already a member of a team".to_string())
        } else {
            AppError::Database(err)
        }
    })?;

    let mut active: teams::ActiveModel = team.clone().into();
    active.updated_at = Set(now);
    active.updated_by = Set(Some(auth.user.id));
    let updated_team = teams_repo::update_team(&txn, active).await?;

    let pairs = teams_repo::list_team_members_with_users(&txn, &[updated_team.id]).await?;
    record_audit(
        &txn,
        Some(auth.user.id),
        "TEAM_MEMBER_JOINED",
        "teams",
        Some(updated_team.id),
        None,
        json!({ "memberId": auth.user.id }),
    )
    .await?;

    txn.commit().await?;

    Ok(build_team_detail(
        updated_team,
        pairs,
        settings.min_team_size,
        settings.max_team_size,
        false,
    ))
}
