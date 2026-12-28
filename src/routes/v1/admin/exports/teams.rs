//! Route definition for `GET /api/v1/admin/exports/teams`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::admin::exports::export_teams_handler;
use crate::state::AppState;

/// Registers `GET /teams`.
pub fn router() -> Router<AppState> {
    Router::new().route("/teams", get(export_teams_handler))
}
