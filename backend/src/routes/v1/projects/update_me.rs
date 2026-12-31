//! Route for `PATCH /api/v1/projects/me`.

use axum::Router;
use axum::routing::patch;

use crate::handlers::v1::projects::update_my_project_handler;
use crate::state::AppState;

/// Registers `PATCH /me`.
pub fn router() -> Router<AppState> {
    Router::new().route("/me", patch(update_my_project_handler))
}
