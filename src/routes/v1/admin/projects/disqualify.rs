//! Route definition for `POST /api/v1/admin/projects/{project_id}/disqualify`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::admin::projects::disqualify_project_handler;
use crate::state::AppState;

/// Registers `POST /{project_id}/disqualify`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{project_id}/disqualify", post(disqualify_project_handler))
}
