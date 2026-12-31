//! Handlers for `/api/v1/admin/access`.

pub mod create;
pub mod import;
pub mod list;
pub mod restore;
pub mod revoke;
pub mod update_email;
pub mod update_role;

pub use create::create_access_handler;
pub use import::import_access_handler;
pub use list::list_access_handler;
pub use restore::restore_access_handler;
pub use revoke::revoke_access_handler;
pub use update_email::update_access_email_handler;
pub use update_role::update_access_role_handler;
