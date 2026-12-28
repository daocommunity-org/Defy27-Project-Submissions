//! Project creation, multi-step draft, and submission DTOs (`/api/v1/projects`).

pub mod create_project_request;
pub mod deployment_dto;
pub mod enriched_sponsor_app_dto;
pub mod gallery_image_dto;
pub mod project_award_dto;
pub mod project_completion_dto;
pub mod project_detail_dto;
pub mod project_track_summary_dto;
pub mod public_team_member_dto;
pub mod sponsor_application_dto;
pub mod sponsor_application_input;
pub mod submit_project_request;
pub mod tech_stack_dto;
pub mod update_project_request;

pub use create_project_request::CreateProjectRequest;
pub use deployment_dto::DeploymentDto;
pub use enriched_sponsor_app_dto::EnrichedSponsorApplicationDto;
pub use gallery_image_dto::GalleryImageDto;
pub use project_award_dto::ProjectAwardDto;
pub use project_completion_dto::ProjectCompletionDto;
pub use project_detail_dto::ProjectDetailDto;
pub use project_track_summary_dto::ProjectTrackSummaryDto;
pub use public_team_member_dto::PublicTeamMemberDto;
pub use sponsor_application_dto::SponsorApplicationDto;
pub use sponsor_application_input::SponsorApplicationInput;
pub use submit_project_request::SubmitProjectRequest;
pub use tech_stack_dto::TechStackDto;
pub use update_project_request::UpdateProjectRequest;
