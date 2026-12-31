//! Options for offline singleton root `ADMIN` bootstrap and rotation.

/// Input options passed to [`super::bootstrap_admin`].
#[derive(Debug, Clone)]
pub struct BootstrapAdminOptions {
    /// Approved root `ADMIN` email address.
    pub email: String,
    /// When `true`, allows replacing/resetting the singleton admin row and revokes all active admin sessions.
    pub rotate: bool,
    /// Mandatory reason when `rotate == true`.
    pub reason: Option<String>,
}
