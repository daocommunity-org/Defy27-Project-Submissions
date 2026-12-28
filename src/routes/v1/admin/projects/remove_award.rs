//! Route definition for `DELETE /api/v1/admin/projects/{project_id}/awards/{prize_id}`.

use axum::Router;
use axum::routing::delete;

use crate::handlers::v1::admin::projects::remove_project_award_handler;
use crate::state::AppState;

/// Registers `DELETE /{project_id}/awards/{prize_id}`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/{project_id}/awards/{prize_id}",
        delete(remove_project_award_handler),
    )
}
