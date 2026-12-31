//! Global session logout route (`POST /logout-all`).

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::auth::logout_all::logout_all_handler;
use crate::state::AppState;

/// Builds the global logout router (`POST /logout-all`).
pub fn router() -> Router<AppState> {
    Router::new().route("/logout-all", post(logout_all_handler))
}
