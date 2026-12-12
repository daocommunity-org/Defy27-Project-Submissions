//! Health check route definitions for API v1.

use axum::routing::get;
use axum::Router;

use crate::handlers::v1::health::health_handler;

/// Builds the v1 health check router (`GET /health`).
pub fn router() -> Router {
    Router::new().route("/health", get(health_handler))
}
