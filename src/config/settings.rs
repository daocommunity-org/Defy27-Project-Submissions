//! Application configuration loaded from environment variables.

use std::fmt;

use openidconnect::url::Url;
use serde::Deserialize;

use crate::config::AppEnv;

/// Application configuration parsed from environment variables.
///
/// Implements a custom [`fmt::Debug`] that redacts secret fields.
#[derive(Clone, Deserialize)]
pub struct Config {
    /// Runtime environment (`APP_ENV`, defaults to `production` — fail-closed).
    #[serde(default)]
    pub app_env: AppEnv,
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

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("app_env", &self.app_env)
            .field("database_url", &"[REDACTED]")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("google_client_id", &self.google_client_id)
            .field("google_client_secret", &"[REDACTED]")
            .field("google_redirect_uri", &self.google_redirect_uri)
            .field("frontend_origin", &self.frontend_origin)
            .field("oauth_pkce_key", &"[REDACTED]")
            .field("cookie_secure", &self.cookie_secure)
            .finish()
    }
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

fn validate_frontend_origin(raw: &str) {
    let parsed = Url::parse(raw).expect("FRONTEND_ORIGIN must be a valid http:// or https:// URL");
    let valid_scheme = matches!(parsed.scheme(), "http" | "https");
    let valid_host = parsed.host_str().is_some_and(|h| !h.is_empty());
    let no_credentials = parsed.username().is_empty() && parsed.password().is_none();
    let no_subpath = parsed.path().is_empty() || parsed.path() == "/";
    let no_query_or_frag = parsed.query().is_none() && parsed.fragment().is_none();

    if !valid_scheme
        || !valid_host
        || !no_credentials
        || !no_subpath
        || !no_query_or_frag
        || raw.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        panic!(
            "FRONTEND_ORIGIN must be a bare http:// or https:// origin URL (no userinfo, path, query, or fragment)"
        );
    }
}

impl Config {
    /// Loads `.env` (if present) and deserializes environment variables into [`Config`].
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();
        let config =
            envy::from_env::<Config>().expect("failed to load configuration from environment");

        validate_frontend_origin(&config.frontend_origin);

        if config.app_env == AppEnv::Production && !config.cookie_secure {
            panic!("COOKIE_SECURE must be true when APP_ENV=production");
        }

        let pkce_key = config.oauth_pkce_key.trim();
        if (config.cookie_secure || config.app_env == AppEnv::Production)
            && (pkce_key.is_empty()
                || pkce_key == default_oauth_pkce_key()
                || pkce_key.chars().count() < 32)
        {
            panic!(
                "OAUTH_PKCE_KEY must be explicitly set (>= 32 chars) when COOKIE_SECURE=true or APP_ENV=production"
            );
        }

        config
    }
}
