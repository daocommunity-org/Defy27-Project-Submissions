//! Project creation, multi-step draft saving, and submission services (`/api/v1/projects`).

pub mod build_detail;
pub mod create;
pub mod get_me;
pub mod hydrate_awards;
pub mod hydrate_sponsor_apps;
pub mod hydrate_tracks;
pub mod map_public_members;
pub mod normalized_sponsor_app;
pub mod snapshot;
pub mod submit;
pub mod update_me;
pub mod validate_deployments;
pub mod validate_filter_text;
pub mod validate_gallery;
pub mod validate_readiness;
pub mod validate_sponsor_apps;
pub mod validate_tech_stack;

pub use build_detail::build_project_detail;
pub use create::create_project;
pub use get_me::get_my_project;
pub use hydrate_awards::load_awards_by_project_ids;
pub use hydrate_sponsor_apps::load_enriched_sponsor_apps_by_project_ids;
pub use hydrate_tracks::load_track_summaries_by_ids;
pub use map_public_members::map_public_team_members;
pub use normalized_sponsor_app::NormalizedSponsorApp;
pub use snapshot::{
    SubmittedProjectSnapshot, apply_submitted_snapshot, build_submitted_snapshot,
    collect_all_project_media_urls, load_snapshot_enriched_sponsor_apps,
    overlay_snapshot_sponsor_apps, parse_submitted_snapshot, submitted_snapshot_revision,
};
pub use submit::submit_my_project;
pub use update_me::update_my_project;
pub use validate_deployments::normalize_deployments;
pub use validate_filter_text::reject_nul_in_project_filters;
pub use validate_gallery::normalize_gallery_images;
pub use validate_readiness::collect_submission_readiness_errors;
pub use validate_sponsor_apps::normalize_sponsor_applications;
pub use validate_tech_stack::normalize_tech_stack;
