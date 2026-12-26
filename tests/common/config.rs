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
    }
}
