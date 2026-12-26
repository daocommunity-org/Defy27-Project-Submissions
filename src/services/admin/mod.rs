//! Administrative services for root admin bootstrap, sponsor organizations, and allowlist management.

pub mod access;
pub mod bootstrap_admin;
pub mod sponsors;
pub mod validate_pagination;

pub use bootstrap_admin::{BootstrapAdminOptions, BootstrapAdminOutcome, bootstrap_admin};
pub use validate_pagination::validate_pagination;
