//! Google OAuth callback route (`GET /google/callback`).

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::auth::google_callback::google_callback_handler;
use crate::state::AppState;

/// Builds the Google OAuth callback router (`GET /google/callback`).
pub fn router() -> Router<AppState> {
    Router::new().route("/google/callback", get(google_callback_handler))
}
