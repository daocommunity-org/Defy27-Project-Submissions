//! Administrative team handlers (`/api/v1/admin/teams`).

pub mod disband;
pub mod get;
pub mod list;
pub mod transfer_leader;

pub use disband::admin_disband_team_handler;
pub use get::get_admin_team_handler;
pub use list::list_admin_teams_handler;
pub use transfer_leader::admin_transfer_team_leader_handler;
