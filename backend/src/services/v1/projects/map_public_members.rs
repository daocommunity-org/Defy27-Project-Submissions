//! Maps persisted `(team_members, users)` pairs into public-safe [`PublicTeamMemberDto`] entries.

use uuid::Uuid;

use crate::dto::v1::projects::PublicTeamMemberDto;
use crate::models::{team_members, users};

/// Converts team member rows into public DTOs sorted leader-first, then `joined_at ASC`.
///
/// Deliberately omits `email` for sponsor and public showcase responses.
pub fn map_public_team_members(
    leader_id: Uuid,
    mut pairs: Vec<(team_members::Model, users::Model)>,
) -> Vec<PublicTeamMemberDto> {
    pairs.sort_by(|(m1, _), (m2, _)| {
        let l1 = m1.user_id == leader_id;
        let l2 = m2.user_id == leader_id;
        l2.cmp(&l1).then_with(|| m1.joined_at.cmp(&m2.joined_at))
    });

    pairs
        .into_iter()
        .map(|(m, u)| PublicTeamMemberDto {
            user_id: m.user_id,
            display_name: u.display_name,
            avatar_url: u.avatar_url,
            github_url: u.github_url,
            linkedin_url: u.linkedin_url,
            is_leader: m.user_id == leader_id,
        })
        .collect()
}
