//! Route definition for `GET /api/v1/sponsor/projects/export`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::sponsor::export_sponsor_projects_handler;
use crate::state::AppState;

/// Registers `GET /projects/export`.
pub fn router() -> Router<AppState> {
    Router::new().route("/projects/export", get(export_sponsor_projects_handler))
}
