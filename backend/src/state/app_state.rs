//! Shared application state passed to Axum handlers.

use std::sync::Arc;
use std::time::{Duration, Instant};

use openidconnect::reqwest as oidc_reqwest;
use sea_orm::DatabaseConnection;
use tokio::sync::{Mutex, RwLock, Semaphore};

use crate::config::Config;
use crate::utils::auth::google::{GoogleOidcClient, build_google_client, build_oidc_http_client};
use crate::utils::rate_limit::RateLimiter;
use crate::utils::storage::StorageClient;

const OIDC_CACHE_TTL: Duration = Duration::from_secs(3600);
const OIDC_MIN_REFRESH_INTERVAL: Duration = Duration::from_secs(60);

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
    /// Optional S3-compatible object storage client (MinIO locally, Cloudflare R2 in production).
    pub storage: Option<StorageClient>,
    /// Bounded-memory, venue-safe in-memory token-bucket rate limiter.
    pub rate_limiter: RateLimiter,
    /// Global in-flight HTTP request cap used for `503` load shedding.
    pub in_flight_semaphore: Arc<Semaphore>,
    google_oidc_client: CachedOidcClient,
    oidc_refresh_lock: Arc<Mutex<()>>,
}

impl AppState {
    /// Creates a new [`AppState`] instance.
    pub fn new(db: DatabaseConnection, config: Config) -> Self {
        let oidc_http_client = build_oidc_http_client().expect("failed to build OIDC HTTP client");
        let storage = StorageClient::from_config(&config);
        let rate_limiter = RateLimiter::new(config.rate_limit_enabled);
        let in_flight_semaphore = Arc::new(Semaphore::new(config.max_in_flight_requests));
        Self {
            db,
            config,
            oidc_http_client,
            storage,
            rate_limiter,
            in_flight_semaphore,
            google_oidc_client: Arc::new(RwLock::new(None)),
            oidc_refresh_lock: Arc::new(Mutex::new(())),
        }
    }

    /// Replaces the [`RateLimiter`] instance (useful for deterministic integration tests).
    pub fn with_rate_limiter(mut self, rate_limiter: RateLimiter) -> Self {
        self.rate_limiter = rate_limiter;
        self
    }

    /// Replaces the global in-flight concurrency semaphore (useful for load-shedding tests).
    pub fn with_max_in_flight(mut self, max_in_flight: usize) -> Self {
        self.in_flight_semaphore = Arc::new(Semaphore::new(max_in_flight));
        self
    }

    /// Lazily discovers and caches the Google OIDC client with a 1-hour TTL.
    ///
    /// Coalesces concurrent fetches via a refresh mutex so readers never block on network I/O.
    pub async fn google_client(&self) -> Result<GoogleOidcClient, String> {
        if let Some((client, fetched_at)) = self.google_oidc_client.read().await.as_ref()
            && fetched_at.elapsed() < OIDC_CACHE_TTL
        {
            return Ok(client.clone());
        }

        let _refresh_guard = self.oidc_refresh_lock.lock().await;
        if let Some((client, fetched_at)) = self.google_oidc_client.read().await.as_ref()
            && fetched_at.elapsed() < OIDC_CACHE_TTL
        {
            return Ok(client.clone());
        }

        let client = build_google_client(&self.config, &self.oidc_http_client).await?;
        let mut guard = self.google_oidc_client.write().await;
        *guard = Some((client.clone(), Instant::now()));
        Ok(client)
    }

    /// Refreshes the cached Google OIDC discovery metadata and JWKS with cooldown coalescing.
    ///
    /// If the cache was already refreshed within the last 60 seconds, returns the cached client
    /// to prevent outbound discovery/JWKS floods from repeated failing logins.
    pub async fn refresh_google_client(&self) -> Result<GoogleOidcClient, String> {
        if let Some((client, fetched_at)) = self.google_oidc_client.read().await.as_ref()
            && fetched_at.elapsed() < OIDC_MIN_REFRESH_INTERVAL
        {
            return Ok(client.clone());
        }

        let _refresh_guard = self.oidc_refresh_lock.lock().await;
        if let Some((client, fetched_at)) = self.google_oidc_client.read().await.as_ref()
            && fetched_at.elapsed() < OIDC_MIN_REFRESH_INTERVAL
        {
            return Ok(client.clone());
        }

        let client = build_google_client(&self.config, &self.oidc_http_client).await?;
        let mut guard = self.google_oidc_client.write().await;
        *guard = Some((client.clone(), Instant::now()));
        Ok(client)
    }
}
