//! Health check route definitions for API v1.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::health::health_handler;
use crate::state::AppState;

/// Builds the v1 health check router (`GET /health`).
pub fn router() -> Router<AppState> {
    Router::new().route("/health", get(health_handler))
}
