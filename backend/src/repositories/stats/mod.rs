//! SQL aggregate repositories for organizer and sponsor dashboard statistics.

pub mod allowlist_stats;
pub mod project_stats;
pub mod sponsor_stats;
pub mod team_stats;

pub use allowlist_stats::{AllowlistRoleCountRow, get_allowlist_role_counts};
pub use project_stats::{
    ProjectCountsRow, TrackProjectCountRow, get_project_counts_row, get_track_project_counts,
};
pub use sponsor_stats::{
    SponsorOverviewRow, SponsorTrackStatRow, get_sponsor_overview_row, get_sponsor_track_stats,
};
pub use team_stats::{TeamStatsRow, get_team_stats_row};
