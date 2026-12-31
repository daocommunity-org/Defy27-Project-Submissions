//! Full team detail response DTO for OC and root `ADMIN`.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

use crate::dto::v1::teams::TeamMemberDto;

/// Unrestricted team record visible to `OC` and root `ADMIN` (includes `joinCode` and audit columns).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminTeamDto {
    /// Team UUID.
    pub id: Uuid,
    /// Team display name.
    pub name: String,
    /// Team join code (always visible to OC/ADMIN).
    pub join_code: String,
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
    /// All team members sorted leader-first, then `joined_at ASC`.
    pub members: Vec<TeamMemberDto>,
    /// Creation timestamp (UTC).
    pub created_at: DateTime<FixedOffset>,
    /// User who created the team.
    pub created_by: Uuid,
    /// Last update timestamp (UTC).
    pub updated_at: DateTime<FixedOffset>,
    /// User who last modified the team or its membership.
    pub updated_by: Option<Uuid>,
}
