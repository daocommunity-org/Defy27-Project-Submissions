//! Repository functions for `oauth_login_attempts`.

pub mod consume;
pub mod insert;

pub use consume::consume_oauth_attempt;
pub use insert::insert_oauth_attempt;
