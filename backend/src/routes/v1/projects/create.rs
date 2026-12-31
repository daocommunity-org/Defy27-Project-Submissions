//! Route for `POST /api/v1/projects`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::projects::create_project_handler;
use crate::state::AppState;

/// Registers `POST /`.
pub fn router() -> Router<AppState> {
    Router::new().route("/", post(create_project_handler))
}
