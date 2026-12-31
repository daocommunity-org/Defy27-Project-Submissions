//! Route definition for `GET /api/v1/admin/teams`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::admin::teams::list_admin_teams_handler;
use crate::state::AppState;

/// Registers `GET /` returning paginated full team records for `OC`/`ADMIN`.
pub fn router() -> Router<AppState> {
    Router::new().route("/", get(list_admin_teams_handler))
}
