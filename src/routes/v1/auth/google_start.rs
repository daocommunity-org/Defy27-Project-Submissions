//! Google OAuth start route (`GET /google/start`).

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::auth::google_start::google_start_handler;
use crate::state::AppState;

/// Builds the Google OAuth initiation router (`GET /google/start`).
pub fn router() -> Router<AppState> {
    Router::new().route("/google/start", get(google_start_handler))
}
