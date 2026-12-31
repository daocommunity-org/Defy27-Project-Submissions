//! Route definition for `GET /api/v1/admin/projects`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::admin::projects::list_admin_projects_handler;
use crate::state::AppState;

/// Registers `GET /`.
pub fn router() -> Router<AppState> {
    Router::new().route("/", get(list_admin_projects_handler))
}
