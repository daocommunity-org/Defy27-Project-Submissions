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
    /// S3-compatible endpoint URL (`S3_ENDPOINT`, e.g. MinIO locally or Cloudflare R2 in production).
    #[serde(default)]
    pub s3_endpoint: String,
    /// S3 signing region (`S3_REGION`, defaults to `"auto"` for Cloudflare R2).
    #[serde(default = "default_s3_region")]
    pub s3_region: String,
    /// Target bucket name for uploaded images and videos (`S3_BUCKET`).
    #[serde(default)]
    pub s3_bucket: String,
    /// S3 access key ID (`S3_ACCESS_KEY_ID`).
    #[serde(default)]
    pub s3_access_key_id: String,
    /// S3 secret access key (`S3_SECRET_ACCESS_KEY`).
    #[serde(default)]
    pub s3_secret_access_key: String,
    /// Optional public CDN/custom-domain base URL for uploaded media (`S3_PUBLIC_BASE_URL`).
    #[serde(default)]
    pub s3_public_base_url: String,
    /// Whether to force path-style S3 addressing (`S3_FORCE_PATH_STYLE`, `true` for MinIO, `false` for R2).
    #[serde(default)]
    pub s3_force_path_style: bool,
    /// When `true`, `POST /api/v1/media/images` accepts only verified WebP images (`MEDIA_IMAGES_WEBP_ONLY`).
    #[serde(default)]
    pub media_images_webp_only: bool,
    /// Whether in-memory venue-safe rate limiting is enabled (`RATE_LIMIT_ENABLED`, defaults to `true`).
    #[serde(default = "default_rate_limit_enabled")]
    pub rate_limit_enabled: bool,
    /// Maximum concurrent in-flight HTTP requests before load shedding with `503` (`MAX_IN_FLIGHT_REQUESTS`, defaults to `256`).
    #[serde(default = "default_max_in_flight_requests")]
    pub max_in_flight_requests: usize,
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
            .field("s3_endpoint", &self.s3_endpoint)
            .field("s3_region", &self.s3_region)
            .field("s3_bucket", &self.s3_bucket)
            .field("s3_access_key_id", &self.s3_access_key_id)
            .field("s3_secret_access_key", &"[REDACTED]")
            .field("s3_public_base_url", &self.s3_public_base_url)
            .field("s3_force_path_style", &self.s3_force_path_style)
            .field("media_images_webp_only", &self.media_images_webp_only)
            .field("rate_limit_enabled", &self.rate_limit_enabled)
            .field("max_in_flight_requests", &self.max_in_flight_requests)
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

fn default_s3_region() -> String {
    "auto".to_string()
}

fn default_rate_limit_enabled() -> bool {
    true
}

fn default_max_in_flight_requests() -> usize {
    256
}

fn validate_optional_http_endpoint(raw: &str, name: &str, require_https: bool) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return;
    }
    let parsed = Url::parse(trimmed)
        .unwrap_or_else(|_| panic!("{name} must be a valid http:// or https:// URL"));
    let valid_scheme = if require_https {
        parsed.scheme() == "https"
    } else {
        matches!(parsed.scheme(), "http" | "https")
    };
    let valid_host = parsed.host_str().is_some_and(|h| !h.is_empty());
    let no_credentials = parsed.username().is_empty() && parsed.password().is_none();
    let no_query_or_frag = parsed.query().is_none() && parsed.fragment().is_none();
    if !valid_scheme
        || !valid_host
        || !no_credentials
        || !no_query_or_frag
        || trimmed.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        panic!(
            "{name} must be a valid {} URL without credentials, query, fragment, or whitespace",
            if require_https {
                "https://"
            } else {
                "http:// or https://"
            }
        );
    }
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
    /// Returns `true` when all required S3/R2 object storage settings are configured.
    pub fn is_storage_configured(&self) -> bool {
        !self.s3_endpoint.trim().is_empty()
            && !self.s3_bucket.trim().is_empty()
            && !self.s3_access_key_id.trim().is_empty()
            && !self.s3_secret_access_key.trim().is_empty()
    }

    /// Loads `.env` (if present) and deserializes environment variables into [`Config`].
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();
        let config =
            envy::from_env::<Config>().expect("failed to load configuration from environment");

        validate_frontend_origin(&config.frontend_origin);
        let require_https = config.app_env == AppEnv::Production;
        validate_optional_http_endpoint(&config.s3_endpoint, "S3_ENDPOINT", require_https);
        validate_optional_http_endpoint(
            &config.s3_public_base_url,
            "S3_PUBLIC_BASE_URL",
            require_https,
        );
        if config.is_storage_configured()
            && !config.s3_force_path_style
            && config.s3_public_base_url.trim().is_empty()
        {
            panic!(
                "S3_PUBLIC_BASE_URL must be set when S3_FORCE_PATH_STYLE=false (e.g. Cloudflare R2 public/custom domain)"
            );
        }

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

        if !(1..=65_536).contains(&config.max_in_flight_requests) {
            panic!("MAX_IN_FLIGHT_REQUESTS must be between 1 and 65536");
        }

        config
    }
}
