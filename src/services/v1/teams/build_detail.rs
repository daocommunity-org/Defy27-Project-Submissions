//! Maps and sorts team members and builds [`TeamDetailDto`].

use crate::dto::v1::teams::{TeamDetailDto, TeamMemberDto};
use crate::models::{team_members, teams, users};

/// Builds a leader-first, `joined_at ASC` sorted list of [`TeamMemberDto`]s.
pub fn map_team_members(
    leader_id: uuid::Uuid,
    pairs: Vec<(team_members::Model, users::Model)>,
) -> Vec<TeamMemberDto> {
    let mut members: Vec<TeamMemberDto> = pairs
        .into_iter()
        .map(|(m, u)| TeamMemberDto {
            user_id: u.id,
            email: u.email,
            display_name: u.display_name,
            avatar_url: u.avatar_url,
            github_url: u.github_url,
            linkedin_url: u.linkedin_url,
            is_leader: u.id == leader_id,
            joined_at: m.joined_at,
        })
        .collect();

    members.sort_by(|a, b| {
        b.is_leader
            .cmp(&a.is_leader)
            .then_with(|| a.joined_at.cmp(&b.joined_at))
            .then_with(|| a.user_id.cmp(&b.user_id))
    });
    members
}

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
