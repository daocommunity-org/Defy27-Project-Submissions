//! Administrative team v1 DTOs (`/api/v1/admin/teams`).

pub mod admin_team_dto;
pub mod admin_transfer_leader_request;
pub mod list_admin_teams_query;
pub mod list_admin_teams_response;

pub use admin_team_dto::AdminTeamDto;
pub use admin_transfer_leader_request::AdminTransferLeaderRequest;
pub use list_admin_teams_query::ListAdminTeamsQuery;
pub use list_admin_teams_response::ListAdminTeamsResponse;
