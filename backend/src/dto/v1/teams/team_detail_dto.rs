//! Participant-facing team detail response DTO.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

use crate::dto::v1::teams::TeamMemberDto;

/// Full detail view of a participant's own team.
///
/// `joinCode` is included **only** when the caller is the team leader.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamDetailDto {
    /// Team UUID.
    pub id: Uuid,
    /// Team display name.
    pub name: String,
    /// Secret team join code (present only for the team leader).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub join_code: Option<String>,
    /// Current team leader's user UUID.
    pub leader_id: Uuid,
    /// Current number of members in the team.
    pub member_count: u64,
    /// Configured minimum team size from `event_settings`.
    pub min_team_size: i32,
    /// Configured maximum team size from `event_settings`.
    pub max_team_size: i32,
    /// Whether `member_count` is within `[min_team_size, max_team_size]`.
    pub meets_min_size: bool,
    /// Team members sorted leader-first, then `joined_at ASC`.
    pub members: Vec<TeamMemberDto>,
    /// Team creation timestamp.
    pub created_at: DateTime<FixedOffset>,
    /// Last team/membership update timestamp.
    pub updated_at: DateTime<FixedOffset>,
}
