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
}

fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_port() -> u16 {
    3000
}

impl Config {
    /// Loads `.env` (if present) and deserializes environment variables into [`Config`].
    pub fn from_env() -> Self {
        dotenvy::dotenv().ok();
        envy::from_env::<Config>().expect("failed to load configuration from environment")
    }
}
