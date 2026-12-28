//! Route definition for `POST /api/v1/admin/teams/{team_id}/transfer-leader`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::admin::teams::admin_transfer_team_leader_handler;
use crate::state::AppState;

/// Registers `POST /{team_id}/transfer-leader`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/{team_id}/transfer-leader",
        post(admin_transfer_team_leader_handler),
    )
}
