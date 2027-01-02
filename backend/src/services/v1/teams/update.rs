//! Updates team name, rotates join code, and/or transfers leadership (team leader only).

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::teams::{TeamDetailDto, UpdateTeamRequest};
use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::models::enums::{PlatformRole, ProjectStatus};
use crate::models::teams;
use crate::repositories::projects as projects_repo;
use crate::repositories::teams as teams_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::services::common::event::assert_event_window_open;
use crate::services::v1::teams::build_team_detail;
use crate::state::AppState;
use crate::utils::db::is_unique_violation;
use crate::utils::teams::generate_join_code;
use crate::utils::validation::validate_trimmed_required;

const MAX_JOIN_CODE_RETRIES: usize = 5;

/// Leader-only update for renaming a team, rotating its join code, or transferring leadership.
pub async fn update_team(
    state: &AppState,
    auth: &AuthContext,
    team_id: Uuid,
    req: UpdateTeamRequest,
) -> AppResult<TeamDetailDto> {
    let rotate = req.rotate_join_code == Some(true);
    if req.name.is_none() && !rotate && req.leader_id.is_none() {
        return Err(AppError::ValidationFailed {
            message: "At least one update field must be provided".to_string(),
            fields: vec![FieldError {
                path: "__all__".to_string(),
                code: "empty_update".to_string(),
                message: "Provide name, rotateJoinCode=true, or leaderId".to_string(),
            }],
        });
    }

    let mut fields = Vec::new();
    let next_name = validate_trimmed_required(req.name, "name", 80, &mut fields);
    if !fields.is_empty() {
        return Err(AppError::ValidationFailed {
            message: "Invalid team update payload".to_string(),
            fields,
        });
    }

    let txn = state.db.begin().await?;
    reverify_actor_role(&txn, auth, &[PlatformRole::Participant]).await?;
    let now = Utc::now().fixed_offset();
    let settings = assert_event_window_open(&txn, now).await?;

    let existing = teams_repo::find_team_by_id_for_update(&txn, team_id)
        .await?
        .ok_or_else(|| AppError::NotFound("team not found".to_string()))?;

    if existing.leader_id != auth.user.id {
        return Err(AppError::Forbidden(
            "only the team leader can update this team".to_string(),
        ));
    }

    let project = projects_repo::find_project_by_team_id_for_update(&txn, existing.id).await?;
    let has_submitted_project = project.is_some_and(|p| {
        p.status == ProjectStatus::Submitted
            || (p.status == ProjectStatus::Disqualified && p.submitted_at.is_some())
    });
    if has_submitted_project && (next_name.is_some() || rotate) {
        return Err(AppError::Conflict(
            "only team leadership transfer is allowed after its project has been submitted"
                .to_string(),
        ));
    }

    let mut changed_fields: Vec<&'static str> = Vec::new();
    let mut active: teams::ActiveModel = existing.clone().into();

    if let Some(ref name) = next_name {
        if teams_repo::find_team_by_name(&txn, name)
            .await?
            .is_some_and(|found| found.id != existing.id)
        {
            return Err(AppError::Conflict("team name already exists".to_string()));
        }
        active.name = Set(name.clone());
        changed_fields.push("name");
    }

    if let Some(new_leader_id) = req.leader_id {
        if new_leader_id == auth.user.id {
            return Err(AppError::Conflict(
                "user is already the team leader".to_string(),
            ));
        }
        let target_member = teams_repo::find_member_by_user_id(&txn, new_leader_id).await?;
        if target_member.is_none_or(|m| m.team_id != existing.id) {
            return Err(AppError::ValidationFailed {
                message: "Invalid leadership transfer target".to_string(),
                fields: vec![FieldError {
                    path: "leaderId".to_string(),
                    code: "not_a_member".to_string(),
                    message: "New leader must be an existing member of this team".to_string(),
                }],
            });
        }
        active.leader_id = Set(new_leader_id);
        changed_fields.push("leaderId");
    }

    active.updated_at = Set(now);
    active.updated_by = Set(Some(auth.user.id));

    let updated = if rotate {
        changed_fields.push("joinCode");
        let mut saved: Option<teams::Model> = None;
        for attempt in 0..MAX_JOIN_CODE_RETRIES {
            let sp = txn.begin().await?;
            let mut candidate = active.clone();
            candidate.join_code = Set(generate_join_code());
            match teams_repo::update_team(&sp, candidate).await {
                Ok(team) => {
                    sp.commit().await?;
                    saved = Some(team);
                    break;
                }
                Err(err) if is_unique_violation(&err) => {
                    sp.rollback().await?;
                    if let Some(ref name) = next_name
                        && teams_repo::find_team_by_name(&txn, name)
                            .await?
                            .is_some_and(|found| found.id != existing.id)
                    {
                        return Err(AppError::Conflict("team name already exists".to_string()));
                    }
                    if attempt + 1 == MAX_JOIN_CODE_RETRIES {
                        return Err(AppError::Internal(
                            "failed to rotate unique team join code".to_string(),
                        ));
                    }
                }
                Err(err) => {
                    sp.rollback().await?;
                    return Err(AppError::Database(err));
                }
            }
        }
        saved.expect("loop either broke with updated team or returned err")
    } else {
        teams_repo::update_team(&txn, active).await.map_err(|err| {
            if is_unique_violation(&err) {
                AppError::Conflict("team name already exists".to_string())
            } else {
                AppError::Database(err)
            }
        })?
    };

    let pairs = teams_repo::list_team_members_with_users(&txn, &[updated.id]).await?;
    record_audit(
        &txn,
        Some(auth.user.id),
        "TEAM_UPDATED",
        "teams",
        Some(updated.id),
        None,
        json!({ "changedFields": changed_fields }),
    )
    .await?;

    txn.commit().await?;

    let caller_is_leader = updated.leader_id == auth.user.id;
    Ok(build_team_detail(
        updated,
        pairs,
        settings.min_team_size,
        settings.max_team_size,
        caller_is_leader,
    ))
}
