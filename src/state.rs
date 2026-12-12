//! Shared application state passed to Axum handlers.

use sea_orm::DatabaseConnection;

use crate::config::Config;

/// Shared state available to all route handlers via `axum::extract::State`.
#[derive(Clone)]
pub struct AppState {
    /// SeaORM database connection pool.
    pub db: DatabaseConnection,
    /// Loaded application configuration.
    pub config: Config,
}

impl AppState {
    /// Creates a new [`AppState`] instance.
    pub fn new(db: DatabaseConnection, config: Config) -> Self {
        Self { db, config }
    }
}
