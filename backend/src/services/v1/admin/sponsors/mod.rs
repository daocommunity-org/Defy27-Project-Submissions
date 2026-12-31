//! Sponsor organization management services.

pub mod create;
pub mod get;
pub mod list;
pub mod update;

pub use create::create_sponsor;
pub use get::get_sponsor;
pub use list::list_sponsors;
pub use update::update_sponsor;
