//! CSRF token rotation route (`GET /csrf`).

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::auth::csrf::csrf_handler;
use crate::state::AppState;

/// Builds the CSRF rotation router (`GET /csrf`).
pub fn router() -> Router<AppState> {
    Router::new().route("/csrf", get(csrf_handler))
}
