//! Maps and sorts team members leader-first, then `joined_at ASC`.

use uuid::Uuid;

use crate::dto::v1::teams::TeamMemberDto;
use crate::models::{team_members, users};

/// Builds a leader-first, `joined_at ASC` sorted list of [`TeamMemberDto`]s.
pub fn map_team_members(
    leader_id: Uuid,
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
