//! Shared DTOs reused across API v1 resources.

pub mod pagination;
pub mod reason_request;

pub use pagination::PaginationDto;
pub use reason_request::ReasonRequest;
