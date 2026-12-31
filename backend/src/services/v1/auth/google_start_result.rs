//! Result type returned when initiating Google OAuth 2.0 / OIDC login.

/// Redirect URL and browser-binding cookie secret produced by [`super::start_google_login`].
pub struct GoogleStartResult {
    /// Redirect URL to Google's authorization endpoint.
    pub auth_url: String,
    /// Browser-binding secret to store in the `oauth_bind` cookie.
    pub browser_binding: String,
}
