//! Verified Google OIDC claims struct.

/// Verified claims extracted from Google's OIDC ID token.
#[derive(Debug, Clone)]
pub struct GoogleClaims {
    /// Verified issuer URL (`https://accounts.google.com`).
    pub issuer: String,
    /// Google's permanent user identifier (`sub`).
    pub subject: String,
    /// Normalized lowercase verified email address.
    pub email: String,
    /// Display name from Google profile.
    pub name: Option<String>,
    /// Profile picture URL from Google profile.
    pub picture: Option<String>,
}
