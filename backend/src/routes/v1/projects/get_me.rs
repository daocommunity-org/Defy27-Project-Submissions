//! Route for `GET /api/v1/projects/me`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::projects::get_my_project_handler;
use crate::state::AppState;

/// Registers `GET /me`.
pub fn router() -> Router<AppState> {
    Router::new().route("/me", get(get_my_project_handler))
}
