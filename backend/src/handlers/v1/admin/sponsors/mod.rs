//! Handlers for `/api/v1/admin/sponsors`.

pub mod create;
pub mod get;
pub mod list;
pub mod update;

pub use create::create_sponsor_handler;
pub use get::get_sponsor_handler;
pub use list::list_sponsors_handler;
pub use update::update_sponsor_handler;
