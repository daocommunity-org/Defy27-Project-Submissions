//! Offline singleton root `ADMIN` bootstrap service module.

pub mod options;
pub mod outcome;
pub mod run;

pub use options::BootstrapAdminOptions;
pub use outcome::BootstrapAdminOutcome;
pub use run::bootstrap_admin;
