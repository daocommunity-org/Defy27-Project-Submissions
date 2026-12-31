//! Test configuration builder loaded from environment variables.

use project_submission::config::{AppEnv, Config};

/// Builds a deterministic [`Config`] for integration tests defaulting to [`AppEnv::Production`].
pub fn test_config() -> Config {
    test_config_with_env(AppEnv::Production)
}

/// Builds a deterministic [`Config`] for integration tests with an explicit [`AppEnv`].
pub fn test_config_with_env(app_env: AppEnv) -> Config {
    dotenvy::dotenv().ok();
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set to run database tests");

    Config {
        app_env,
        database_url,
        host: "127.0.0.1".to_string(),
        port: 0,
        google_client_id: String::new(),
        google_client_secret: String::new(),
        google_redirect_uri: "http://localhost:3000/api/v1/auth/google/callback".to_string(),
        frontend_origin: "http://localhost:5173".to_string(),
        oauth_pkce_key: "test-suite-pkce-secret-key-32bytes".to_string(),
        cookie_secure: false,
        s3_endpoint: std::env::var("S3_ENDPOINT").unwrap_or_default(),
        s3_region: std::env::var("S3_REGION").unwrap_or_else(|_| "auto".to_string()),
        s3_bucket: std::env::var("S3_BUCKET").unwrap_or_default(),
        s3_access_key_id: std::env::var("S3_ACCESS_KEY_ID").unwrap_or_default(),
        s3_secret_access_key: std::env::var("S3_SECRET_ACCESS_KEY").unwrap_or_default(),
        s3_public_base_url: std::env::var("S3_PUBLIC_BASE_URL").unwrap_or_default(),
        s3_force_path_style: std::env::var("S3_FORCE_PATH_STYLE")
            .map(|v| v.eq_ignore_ascii_case("true") || v == "1")
            .unwrap_or(false),
        media_images_webp_only: false,
        rate_limit_enabled: true,
        max_in_flight_requests: 256,
    }
}
