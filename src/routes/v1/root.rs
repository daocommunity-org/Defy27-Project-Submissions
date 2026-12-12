//! Root route definitions for API v1.

use axum::routing::get;
use axum::Router;

use crate::handlers::v1::root::root_handler;

/// Builds the v1 root router (`GET /`).
pub fn router() -> Router {
    Router::new().route("/", get(root_handler))
}

