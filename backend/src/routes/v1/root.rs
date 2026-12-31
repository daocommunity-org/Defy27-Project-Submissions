//! Root route definitions for API v1.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::root::root_handler;
use crate::state::AppState;

/// Builds the v1 root router (`GET /`).
pub fn router() -> Router<AppState> {
    Router::new().route("/", get(root_handler))
}
