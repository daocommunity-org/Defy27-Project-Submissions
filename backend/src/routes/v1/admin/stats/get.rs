//! Route definition for `GET /api/v1/admin/stats`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::admin::stats::get_admin_stats_handler;
use crate::state::AppState;

/// Registers `GET /`.
pub fn router() -> Router<AppState> {
    Router::new().route("/", get(get_admin_stats_handler))
}
