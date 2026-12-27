//! Administrative team v1 HTTP handlers (`/api/v1/admin/teams`).

pub mod get;
pub mod list;

pub use get::get_admin_team_handler;
pub use list::list_admin_teams_handler;
