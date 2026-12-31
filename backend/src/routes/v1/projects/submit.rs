//! Route for `POST /api/v1/projects/me/submit`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::projects::submit_my_project_handler;
use crate::state::AppState;

/// Registers `POST /me/submit`.
pub fn router() -> Router<AppState> {
    Router::new().route("/me/submit", post(submit_my_project_handler))
}
