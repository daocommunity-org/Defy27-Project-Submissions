//! Fetches full detail for a single team (`OC` and root `ADMIN`).

use sea_orm::ConnectionTrait;
use uuid::Uuid;

use crate::dto::v1::admin::teams::AdminTeamDto;
use crate::errors::{AppError, AppResult};
use crate::repositories::event as event_repo;
use crate::repositories::teams as teams_repo;
use crate::services::v1::teams::map_team_members;
use crate::state::AppState;

const DEFAULT_MIN_TEAM_SIZE: i32 = 4;
const DEFAULT_MAX_TEAM_SIZE: i32 = 6;

/// Returns full team details (including `joinCode`, all member profiles, and audit metadata).
pub async fn get_admin_team(state: &AppState, team_id: Uuid) -> AppResult<AdminTeamDto> {
    get_admin_team_with_conn(&state.db, team_id).await
}

/// Fetches full team details using an existing database connection or transaction.
pub async fn get_admin_team_with_conn<C: ConnectionTrait>(
    db: &C,
    team_id: Uuid,
) -> AppResult<AdminTeamDto> {
    let team = teams_repo::find_team_by_id(db, team_id)
        .await?
        .ok_or_else(|| AppError::NotFound("team not found".to_string()))?;

    let pairs = teams_repo::list_team_members_with_users(db, &[team.id]).await?;
    let (event_min_size, event_max_size) = match event_repo::find_event_settings(db).await? {
        Some(s) => (s.min_team_size, s.max_team_size),
        None => (DEFAULT_MIN_TEAM_SIZE, DEFAULT_MAX_TEAM_SIZE),
    };

    let members = map_team_members(team.leader_id, pairs);
    let member_count = members.len() as u64;
    let meets_min_size = member_count >= u64::try_from(event_min_size).unwrap_or(0)
        && member_count <= u64::try_from(event_max_size).unwrap_or(u64::MAX);

    Ok(AdminTeamDto {
        id: team.id,
        name: team.name,
        join_code: team.join_code,
        leader_id: team.leader_id,
        member_count,
        min_team_size: event_min_size,
        max_team_size: event_max_size,
        meets_min_size,
        members,
        created_at: team.created_at,
        created_by: team.created_by,
        updated_at: team.updated_at,
        updated_by: team.updated_by,
    })
}
