//! Application configuration loaded from environment variables.

use serde::Deserialize;

/// Application configuration parsed from environment variables.
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    /// PostgreSQL connection string (`DATABASE_URL`).
    pub database_url: String,
    /// Host address to bind the HTTP server (`HOST`, defaults to `0.0.0.0`).
    #[serde(default = "default_host")]
    pub host: String,
    /// Port to bind the HTTP server (`PORT`, defaults to `3000`).
    #[serde(default = "default_port")]
    pub port: u16,
    /// Google OAuth 2.0 Client ID (`GOOGLE_CLIENT_ID`).
    #[serde(default)]
    pub google_client_id: String,
    /// Google OAuth 2.0 Client Secret (`GOOGLE_CLIENT_SECRET`).
    #[serde(default)]
    pub google_client_secret: String,
    /// Google OAuth 2.0 Redirect URI (`GOOGLE_REDIRECT_URI`).
    #[serde(default = "default_google_redirect_uri")]
    pub google_redirect_uri: String,
    /// Trusted frontend origin for redirects and `Origin` CSRF checks (`FRONTEND_ORIGIN`).
    #[serde(default = "default_frontend_origin")]
    pub frontend_origin: String,
    /// Secret used to derive the 32-byte AES-256-GCM key for encrypting PKCE verifiers (`OAUTH_PKCE_KEY`).
    #[serde(default = "default_oauth_pkce_key")]
    pub oauth_pkce_key: String,
    /// Whether auth cookies require HTTPS (`COOKIE_SECURE`, defaults to `true`; set `false` for local HTTP).
    #[serde(default = "default_cookie_secure")]
    pub cookie_secure: bool,
}

fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_port() -> u16 {
    3000
}

fn default_google_redirect_uri() -> String {
    "http://localhost:3000/api/v1/auth/google/callback".to_string()
}

fn default_frontend_origin() -> String {
    "http://localhost:5173".to_string()
}

fn default_oauth_pkce_key() -> String {
    "dev-insecure-pkce-key-change-in-production".to_string()
}

fn default_cookie_secure() -> bool {
    true
}

impl Config {
    /// Loads `.env` (if present) and deserializes environment variables into [`Config`].
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();
        let config =
            envy::from_env::<Config>().expect("failed to load configuration from environment");
        if config.cookie_secure && config.oauth_pkce_key == default_oauth_pkce_key() {
            panic!("OAUTH_PKCE_KEY must be explicitly set when COOKIE_SECURE=true");
        }
        config
    }
}
