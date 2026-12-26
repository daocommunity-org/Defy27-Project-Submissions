//! Outcome returned by offline singleton root `ADMIN` bootstrap and rotation.

/// Result produced by [`super::bootstrap_admin`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootstrapAdminOutcome {
    /// Singleton row was created for the first time.
    Created(String),
    /// Singleton row was already active with the same email (idempotent no-op).
    AlreadyConfigured(String),
    /// Singleton row was rotated/reset and active admin sessions were revoked.
    Rotated {
        /// Previously configured email address.
        old_email: String,
        /// Newly configured email address.
        new_email: String,
        /// Number of active admin sessions revoked.
        revoked_sessions: u64,
    },
}
