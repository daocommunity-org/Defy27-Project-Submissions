//! Builds participant-facing [`TeamDetailDto`].

use crate::dto::v1::teams::TeamDetailDto;
use crate::models::{team_members, teams, users};
use crate::services::v1::teams::map_team_members;

/// Builds a participant-facing [`TeamDetailDto`], exposing `joinCode` only to the team leader.
pub fn build_team_detail(
    team: teams::Model,
    pairs: Vec<(team_members::Model, users::Model)>,
    min_team_size: i32,
    max_team_size: i32,
    include_join_code: bool,
) -> TeamDetailDto {
    let members = map_team_members(team.leader_id, pairs);
    let member_count = members.len() as u64;
    let meets_min_size = member_count >= u64::try_from(min_team_size).unwrap_or(0)
        && member_count <= u64::try_from(max_team_size).unwrap_or(u64::MAX);

    TeamDetailDto {
        id: team.id,
        name: team.name,
        join_code: include_join_code.then_some(team.join_code),
        leader_id: team.leader_id,
        member_count,
        min_team_size,
        max_team_size,
        meets_min_size,
        members,
        created_at: team.created_at,
        updated_at: team.updated_at,
    }
}
