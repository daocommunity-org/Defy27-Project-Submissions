//! Team member profile DTO shared between participant and OC/ADMIN team views.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

/// Public-to-teammates/staff profile of a team member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamMemberDto {
    /// Member's user UUID.
    pub user_id: Uuid,
    /// Member's email address.
    pub email: String,
    /// Member's display name.
    pub display_name: String,
    /// Optional profile avatar URL.
    pub avatar_url: Option<String>,
    /// Optional GitHub profile URL.
    pub github_url: Option<String>,
    /// Optional LinkedIn profile URL.
    pub linkedin_url: Option<String>,
    /// Whether this member is currently the team leader.
    pub is_leader: bool,
    /// Timestamp when the member joined the team.
    pub joined_at: DateTime<FixedOffset>,
}
