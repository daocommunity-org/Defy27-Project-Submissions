//! Fetches the authenticated participant's current team (available even after `end_at`).

use crate::dto::v1::teams::TeamDetailDto;
use crate::errors::{AppError, AppResult};
use crate::middleware::auth::AuthContext;
use crate::repositories::event as event_repo;
use crate::repositories::teams as teams_repo;
use crate::services::v1::teams::build_team_detail;
use crate::state::AppState;

const DEFAULT_MIN_TEAM_SIZE: i32 = 4;
const DEFAULT_MAX_TEAM_SIZE: i32 = 6;

/// Returns the caller's current team and members (`joinCode` included only for the leader).
pub async fn get_my_team(state: &AppState, auth: &AuthContext) -> AppResult<TeamDetailDto> {
    let membership = teams_repo::find_member_by_user_id(&state.db, auth.user.id)
        .await?
        .ok_or_else(|| AppError::NotFound("you are not a member of any team".to_string()))?;

    let team = teams_repo::find_team_by_id(&state.db, membership.team_id)
        .await?
        .ok_or_else(|| AppError::NotFound("team not found".to_string()))?;

    let pairs = teams_repo::list_team_members_with_users(&state.db, &[team.id]).await?;
    let (min_size, max_size) = match event_repo::find_event_settings(&state.db).await? {
        Some(s) => (s.min_team_size, s.max_team_size),
        None => (DEFAULT_MIN_TEAM_SIZE, DEFAULT_MAX_TEAM_SIZE),
    };

    let is_leader = team.leader_id == auth.user.id;
    Ok(build_team_detail(
        team, pairs, min_size, max_size, is_leader,
    ))
}
