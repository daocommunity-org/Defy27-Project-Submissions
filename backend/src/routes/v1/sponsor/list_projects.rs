//! Route definition for `GET /api/v1/sponsor/projects`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::sponsor::list_sponsor_projects_handler;
use crate::state::AppState;

/// Registers `GET /projects`.
pub fn router() -> Router<AppState> {
    Router::new().route("/projects", get(list_sponsor_projects_handler))
}
