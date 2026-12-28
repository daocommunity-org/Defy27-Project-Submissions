//! Route definition for `GET /api/v1/sponsor/projects/{project_id}`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::sponsor::get_sponsor_project_handler;
use crate::state::AppState;

/// Registers `GET /projects/{project_id}`.
pub fn router() -> Router<AppState> {
    Router::new().route("/projects/{project_id}", get(get_sponsor_project_handler))
}
