//! Administrative user account kill-switch handlers (`/api/v1/admin/users`).

pub mod disable;
pub mod enable;

pub use disable::disable_user_handler;
pub use enable::enable_user_handler;
