//! Route definition for `GET /api/v1/sponsor/stats`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::sponsor::get_sponsor_stats_handler;
use crate::state::AppState;

/// Registers `GET /stats`.
pub fn router() -> Router<AppState> {
    Router::new().route("/stats", get(get_sponsor_stats_handler))
}
