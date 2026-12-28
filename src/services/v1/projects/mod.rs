//! Project creation, multi-step draft saving, and submission services (`/api/v1/projects`).

pub mod build_detail;
pub mod create;
pub mod get_me;
pub mod normalized_sponsor_app;
pub mod submit;
pub mod update_me;
pub mod validate_deployments;
pub mod validate_gallery;
pub mod validate_readiness;
pub mod validate_sponsor_apps;
pub mod validate_tech_stack;

pub use build_detail::build_project_detail;
pub use create::create_project;
pub use get_me::get_my_project;
pub use normalized_sponsor_app::NormalizedSponsorApp;
pub use submit::submit_my_project;
pub use update_me::update_my_project;
pub use validate_deployments::normalize_deployments;
pub use validate_gallery::normalize_gallery_images;
pub use validate_readiness::collect_submission_readiness_errors;
pub use validate_sponsor_apps::normalize_sponsor_applications;
pub use validate_tech_stack::normalize_tech_stack;
