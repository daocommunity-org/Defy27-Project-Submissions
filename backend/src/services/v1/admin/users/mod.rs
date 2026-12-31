//! Administrative user account kill-switch services (`/api/v1/admin/users`).

pub mod disable;
pub mod enable;

pub use disable::disable_user;
pub use enable::enable_user;
