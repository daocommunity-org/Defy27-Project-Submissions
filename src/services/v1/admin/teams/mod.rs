//! Administrative team visibility v1 services (`/api/v1/admin/teams`).

pub mod get;
pub mod list;

pub use get::get_admin_team;
pub use list::list_admin_teams;
