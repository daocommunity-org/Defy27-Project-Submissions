//! Route definition for `GET /api/v1/teams/me`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::teams::get_my_team_handler;
use crate::state::AppState;

/// Registers `GET /me` returning the caller's current team.
pub fn router() -> Router<AppState> {
    Router::new().route("/me", get(get_my_team_handler))
}
