//! Route definition for `GET /api/v1/admin/exports/projects`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::admin::exports::export_projects_handler;
use crate::state::AppState;

/// Registers `GET /projects`.
pub fn router() -> Router<AppState> {
    Router::new().route("/projects", get(export_projects_handler))
}
