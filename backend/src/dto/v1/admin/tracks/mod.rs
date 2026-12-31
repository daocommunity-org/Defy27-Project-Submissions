//! Admin track and prize request DTOs (`/api/v1/admin/tracks`).

pub mod create_track_prize_request;
pub mod create_track_request;
pub mod update_track_prize_request;
pub mod update_track_request;

pub use create_track_prize_request::CreateTrackPrizeRequest;
pub use create_track_request::CreateTrackRequest;
pub use update_track_prize_request::UpdateTrackPrizeRequest;
pub use update_track_request::UpdateTrackRequest;
