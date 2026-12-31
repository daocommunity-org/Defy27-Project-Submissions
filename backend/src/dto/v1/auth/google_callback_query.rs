//! Query parameters returned by Google on `GET /api/v1/auth/google/callback`.

use serde::Deserialize;

/// Query parameters returned by Google on OAuth callback.
#[derive(Debug, Deserialize)]
pub struct GoogleCallbackQuery {
    /// Authorization code from Google.
    pub code: Option<String>,
    /// OAuth CSRF state parameter.
    pub state: Option<String>,
    /// Optional OAuth error parameter from Google.
    pub error: Option<String>,
}
