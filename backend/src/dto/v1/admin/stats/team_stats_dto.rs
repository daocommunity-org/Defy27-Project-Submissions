//! Team statistics DTO for `GET /api/v1/admin/stats`.

use serde::Serialize;

/// Aggregate team counts and size-compliance breakdown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamStatsDto {
    /// Total teams.
    pub total_teams: u64,
    /// Teams with member count inside `[minTeamSize, maxTeamSize]`.
    pub valid_size_teams: u64,
    /// Teams outside `[minTeamSize, maxTeamSize]`.
    pub invalid_size_teams: u64,
    /// Total team member rows across all teams.
    pub total_members: u64,
    /// Configured minimum team size.
    pub min_team_size: i32,
    /// Configured maximum team size.
    pub max_team_size: i32,
}
