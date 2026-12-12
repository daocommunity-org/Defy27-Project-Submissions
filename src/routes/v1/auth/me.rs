//! Current user route (`GET /me`).

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::auth::me::me_handler;
use crate::state::AppState;

/// Builds the current-user router (`GET /me`).
pub fn router() -> Router<AppState> {
    Router::new().route("/me", get(me_handler))
}
