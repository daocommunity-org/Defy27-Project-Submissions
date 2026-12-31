//! Session logout route (`POST /logout`).

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::auth::logout::logout_handler;
use crate::state::AppState;

/// Builds the logout router (`POST /logout`).
pub fn router() -> Router<AppState> {
    Router::new().route("/logout", post(logout_handler))
}
