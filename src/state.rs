//! Shared application state passed to Axum handlers.

use std::sync::Arc;

use openidconnect::reqwest as oidc_reqwest;
use sea_orm::DatabaseConnection;
use tokio::sync::OnceCell;

use crate::config::Config;
use crate::utils::auth::google::{GoogleOidcClient, build_google_client, build_oidc_http_client};

/// Shared state available to all route handlers via `axum::extract::State`.
#[derive(Clone)]
pub struct AppState {
    /// SeaORM database connection pool.
    pub db: DatabaseConnection,
    /// Loaded application configuration.
    pub config: Config,
    /// Shared SSRF-safe HTTP client for OIDC requests.
    pub oidc_http_client: oidc_reqwest::Client,
    google_oidc_client: Arc<OnceCell<GoogleOidcClient>>,
}

impl AppState {
    /// Creates a new [`AppState`] instance.
    pub fn new(db: DatabaseConnection, config: Config) -> Self {
        let oidc_http_client = build_oidc_http_client().expect("failed to build OIDC HTTP client");
        Self {
            db,
            config,
            oidc_http_client,
            google_oidc_client: Arc::new(OnceCell::new()),
        }
    }

    /// Lazily discovers and caches the Google OIDC client.
    pub async fn google_client(&self) -> Result<&GoogleOidcClient, String> {
        self.google_oidc_client
            .get_or_try_init(|| build_google_client(&self.config, &self.oidc_http_client))
            .await
    }
}
