//! Administrative project management, disqualification, and award services (`/api/v1/admin/projects`).

pub mod assign_award;
pub mod disqualify;
pub mod get;
pub mod list;
pub mod reinstate;
pub mod remove_award;

pub use assign_award::assign_project_award;
pub use disqualify::disqualify_project;
pub use get::{get_admin_project, get_admin_project_with_conn};
pub use list::list_admin_projects;
pub use reinstate::reinstate_project;
pub use remove_award::remove_project_award;
