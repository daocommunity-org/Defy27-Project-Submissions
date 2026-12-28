//! Route definition for `POST /api/v1/admin/projects/{project_id}/awards`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::admin::projects::assign_project_award_handler;
use crate::state::AppState;

/// Registers `POST /{project_id}/awards`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{project_id}/awards", post(assign_project_award_handler))
}
