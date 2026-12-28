//! Administrative project management handlers (`/api/v1/admin/projects`).

pub mod assign_award;
pub mod disqualify;
pub mod get;
pub mod list;
pub mod reinstate;
pub mod remove_award;

pub use assign_award::assign_project_award_handler;
pub use disqualify::disqualify_project_handler;
pub use get::get_admin_project_handler;
pub use list::list_admin_projects_handler;
pub use reinstate::reinstate_project_handler;
pub use remove_award::remove_project_award_handler;
