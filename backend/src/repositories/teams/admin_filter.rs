//! Filter parameters for paginated OC/Admin team listings.

/// Query filters passed to `list_admin_teams`.
#[derive(Debug, Clone)]
pub struct AdminTeamFilter {
    /// Optional search substring matching team name, join code, or any member's email/display name.
    pub q: Option<String>,
    /// Optional minimum member count filter (inclusive).
    pub min_members: Option<u64>,
    /// Optional maximum member count filter (inclusive).
    pub max_members: Option<u64>,
    /// Optional validity filter against `[event_min_size, event_max_size]`.
    pub valid_size: Option<bool>,
    /// Configured minimum team size from `event_settings`.
    pub event_min_size: i32,
    /// Configured maximum team size from `event_settings`.
    pub event_max_size: i32,
    /// 1-based page index.
    pub page: u64,
    /// Items per page (`1..=100`).
    pub limit: u64,
}
