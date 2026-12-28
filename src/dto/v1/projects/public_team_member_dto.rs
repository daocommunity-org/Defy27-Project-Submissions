//! Public-safe team member profile DTO omitting private fields such as `email`.

use serde::Serialize;
use uuid::Uuid;

/// Team member representation safe for sponsors and the public showcase (no `email`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicTeamMemberDto {
    /// Member's user UUID.
    pub user_id: Uuid,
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
}
