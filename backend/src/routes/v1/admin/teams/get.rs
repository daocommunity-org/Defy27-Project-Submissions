//! Route definition for `GET /api/v1/admin/teams/{team_id}`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::admin::teams::get_admin_team_handler;
use crate::state::AppState;

/// Registers `GET /{team_id}` returning full details for a single team (`OC`/`ADMIN`).
pub fn router() -> Router<AppState> {
    Router::new().route("/{team_id}", get(get_admin_team_handler))
}
