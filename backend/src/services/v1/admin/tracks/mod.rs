//! Admin track and prize services (`/api/v1/admin/tracks`).

pub mod create_prize;
pub mod create_track;
pub mod delete_prize;
pub mod delete_track;
pub mod update_prize;
pub mod update_track;

pub use create_prize::create_track_prize;
pub use create_track::create_track;
pub use delete_prize::delete_track_prize;
pub use delete_track::delete_track;
pub use update_prize::update_track_prize;
pub use update_track::update_track;
