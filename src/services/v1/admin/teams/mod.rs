//! Administrative team services (`/api/v1/admin/teams`).

pub mod disband;
pub mod get;
pub mod list;
pub mod transfer_leader;

pub use disband::admin_disband_team;
pub use get::{get_admin_team, get_admin_team_with_conn};
pub use list::list_admin_teams;
pub use transfer_leader::admin_transfer_team_leader;
