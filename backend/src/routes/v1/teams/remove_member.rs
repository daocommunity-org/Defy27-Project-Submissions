//! Route definition for `DELETE /api/v1/teams/{team_id}/members/{user_id}`.

use axum::Router;
use axum::routing::delete;

use crate::handlers::v1::teams::remove_team_member_handler;
use crate::state::AppState;

/// Registers `DELETE /{team_id}/members/{user_id}` for leader member removal.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/{team_id}/members/{user_id}",
        delete(remove_team_member_handler),
    )
}
