//! Shared application state passed to Axum handlers.

use std::sync::Arc;
use std::time::{Duration, Instant};

use openidconnect::reqwest as oidc_reqwest;
use sea_orm::DatabaseConnection;
use tokio::sync::RwLock;

use crate::config::Config;
use crate::utils::auth::google::{GoogleOidcClient, build_google_client, build_oidc_http_client};

const OIDC_CACHE_TTL: Duration = Duration::from_secs(3600);

type CachedOidcClient = Arc<RwLock<Option<(GoogleOidcClient, Instant)>>>;

/// Shared state available to all route handlers via `axum::extract::State`.
#[derive(Clone)]
pub struct AppState {
    /// SeaORM database connection pool.
    pub db: DatabaseConnection,
    /// Loaded application configuration.
    pub config: Config,
    /// Shared SSRF-safe HTTP client for OIDC requests.
    pub oidc_http_client: oidc_reqwest::Client,
    google_oidc_client: CachedOidcClient,
}

impl AppState {
    /// Creates a new [`AppState`] instance.
    pub fn new(db: DatabaseConnection, config: Config) -> Self {
        let oidc_http_client = build_oidc_http_client().expect("failed to build OIDC HTTP client");
        Self {
            db,
            config,
            oidc_http_client,
            google_oidc_client: Arc::new(RwLock::new(None)),
        }
    }

    /// Lazily discovers and caches the Google OIDC client with a 1-hour TTL.
    pub async fn google_client(&self) -> Result<GoogleOidcClient, String> {
        {
            let guard = self.google_oidc_client.read().await;
            if let Some((client, fetched_at)) = guard.as_ref()
                && fetched_at.elapsed() < OIDC_CACHE_TTL
            {
                return Ok(client.clone());
            }
        }

        let mut guard = self.google_oidc_client.write().await;
        if let Some((client, fetched_at)) = guard.as_ref()
            && fetched_at.elapsed() < OIDC_CACHE_TTL
        {
            return Ok(client.clone());
        }

        let client = build_google_client(&self.config, &self.oidc_http_client).await?;
        *guard = Some((client.clone(), Instant::now()));
        Ok(client)
    }

    /// Unconditionally refreshes the cached Google OIDC discovery metadata and JWKS.
    pub async fn refresh_google_client(&self) -> Result<GoogleOidcClient, String> {
        let client = build_google_client(&self.config, &self.oidc_http_client).await?;
        let mut guard = self.google_oidc_client.write().await;
        *guard = Some((client.clone(), Instant::now()));
        Ok(client)
    }
}
