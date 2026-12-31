//! Administrative event settings v1 services.

pub mod update;
pub mod validate_invariants;

pub use update::update_event_settings;
pub use validate_invariants::{MAX_TEAM_SIZE_CAP, validate_event_invariants};
