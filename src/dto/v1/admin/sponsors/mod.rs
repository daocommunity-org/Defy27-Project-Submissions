//! Sponsor organization DTOs for `/api/v1/admin/sponsors`.

pub mod create_sponsor_request;
pub mod list_sponsors_query;
pub mod list_sponsors_response;
pub mod sponsor_dto;
pub mod update_sponsor_request;

pub use create_sponsor_request::CreateSponsorRequest;
pub use list_sponsors_query::ListSponsorsQuery;
pub use list_sponsors_response::ListSponsorsResponse;
pub use sponsor_dto::SponsorDto;
pub use update_sponsor_request::UpdateSponsorRequest;
