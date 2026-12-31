//! Creates a new hackathon team with the caller as leader and first member.

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::teams::{CreateTeamRequest, TeamDetailDto};
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::models::{team_members, teams};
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

/// Creates a team inside the open event window, enforces 1-team-per-user and unique
/// team name, generates a random join code, and records `TEAM_CREATED`.
pub async fn create_team(
    state: &AppState,
    auth: &AuthContext,
    req: CreateTeamRequest,
) -> AppResult<TeamDetailDto> {
    let mut fields = Vec::new();
    let name = validate_trimmed_required(Some(req.name), "name", 80, &mut fields);
    let name = match (name, fields.is_empty()) {
        (Some(n), true) => n,
        _ => {
            return Err(AppError::ValidationFailed {
                message: "Invalid team name".to_string(),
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

    if teams_repo::find_team_by_name(&txn, &name).await?.is_some() {
        return Err(AppError::Conflict("team name already exists".to_string()));
    }

    let mut created_team: Option<teams::Model> = None;
    for attempt in 0..MAX_JOIN_CODE_RETRIES {
        // Use a SAVEPOINT so a rare join_code collision doesn't abort the outer txn.
        let sp = txn.begin().await?;
        let candidate_code = generate_join_code();
        let insert_res = teams_repo::insert_team(
            &sp,
            teams::ActiveModel {
                id: Set(Uuid::new_v4()),
                name: Set(name.clone()),
                join_code: Set(candidate_code),
                leader_id: Set(auth.user.id),
                created_at: Set(now),
                created_by: Set(auth.user.id),
                updated_at: Set(now),
                updated_by: Set(None),
            },
        )
        .await;

        match insert_res {
            Ok(team) => {
                sp.commit().await?;
                created_team = Some(team);
                break;
            }
            Err(err) if is_unique_violation(&err) => {
                sp.rollback().await?;
                if teams_repo::find_team_by_name(&txn, &name).await?.is_some() {
                    return Err(AppError::Conflict("team name already exists".to_string()));
                }
                if attempt + 1 == MAX_JOIN_CODE_RETRIES {
                    return Err(AppError::Internal(
                        "failed to allocate unique team join code".to_string(),
                    ));
                }
            }
            Err(err) => {
                sp.rollback().await?;
                return Err(AppError::Database(err));
            }
        }
    }

    let team = created_team.expect("loop either broke with team or returned err");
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

    let pairs = teams_repo::list_team_members_with_users(&txn, &[team.id]).await?;
    record_audit(
        &txn,
        Some(auth.user.id),
        "TEAM_CREATED",
        "teams",
        Some(team.id),
        None,
        json!({ "name": &team.name }),
    )
    .await?;

    txn.commit().await?;

    Ok(build_team_detail(
        team,
        pairs,
        settings.min_team_size,
        settings.max_team_size,
        true,
    ))
}
