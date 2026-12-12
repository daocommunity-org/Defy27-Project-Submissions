//! Repository functions for `users`.

pub mod find_by_email;
pub mod find_by_id;
pub mod insert;
pub mod update;

pub use find_by_email::find_user_by_email;
pub use find_by_id::find_user_by_id;
pub use insert::insert_user;
pub use update::update_user;
