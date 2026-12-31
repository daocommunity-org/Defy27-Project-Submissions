//! Repository functions for simplified sponsor organizations (`sponsors`).

pub mod filter;
pub mod find_by_id;
pub mod find_by_id_for_update;
pub mod find_by_name;
pub mod insert;
pub mod list;
pub mod update;

pub use filter::SponsorFilter;
pub use find_by_id::find_sponsor_by_id;
pub use find_by_id_for_update::find_sponsor_by_id_for_update;
pub use find_by_name::find_sponsor_by_name;
pub use insert::insert_sponsor;
pub use list::list_sponsors;
pub use update::update_sponsor;
