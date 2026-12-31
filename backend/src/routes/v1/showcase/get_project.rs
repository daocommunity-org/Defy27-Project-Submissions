//! Route definition for `GET /api/v1/showcase/projects/{slug}`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::showcase::get_showcase_project_handler;
use crate::state::AppState;

/// Registers `GET /projects/{slug}`.
pub fn router() -> Router<AppState> {
    Router::new().route("/projects/{slug}", get(get_showcase_project_handler))
}
