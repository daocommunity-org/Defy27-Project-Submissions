//! Administrative project management and winner award DTOs (`/api/v1/admin/projects`).

pub mod award_project_request;
pub mod list_projects_query;
pub mod list_projects_response;
pub mod project_detail_dto;
pub mod project_summary_dto;

pub use award_project_request::AwardProjectRequest;
pub use list_projects_query::ListAdminProjectsQuery;
pub use list_projects_response::ListAdminProjectsResponse;
pub use project_detail_dto::AdminProjectDetailDto;
pub use project_summary_dto::AdminProjectSummaryDto;
