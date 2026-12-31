//! Outcome enum returned when completing the Google OAuth 2.0 / OIDC callback.

use crate::models::enums::PlatformRole;

/// Outcome of completing the Google OAuth callback.
pub enum GoogleCallbackOutcome {
    /// Login succeeded and a session token was issued.
    Authorized {
        /// Resolved platform role.
        role: PlatformRole,
        /// Raw opaque session token to set in the session cookie.
        session_token: String,
    },
    /// Login was denied or failed; redirect to frontend login error code.
    Denied(&'static str),
}
