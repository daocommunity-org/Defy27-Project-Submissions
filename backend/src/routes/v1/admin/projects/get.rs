//! Route definition for `GET /api/v1/admin/projects/{project_id}`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::admin::projects::get_admin_project_handler;
use crate::state::AppState;

/// Registers `GET /{project_id}`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{project_id}", get(get_admin_project_handler))
}
