//! Route definition for `POST /api/v1/admin/projects/{project_id}/reinstate`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::admin::projects::reinstate_project_handler;
use crate::state::AppState;

/// Registers `POST /{project_id}/reinstate`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{project_id}/reinstate", post(reinstate_project_handler))
}
