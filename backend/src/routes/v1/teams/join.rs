//! Route definition for `POST /api/v1/teams/join`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::teams::join_team_handler;
use crate::state::AppState;

/// Registers `POST /join` for joining a team via join code.
pub fn router() -> Router<AppState> {
    Router::new().route("/join", post(join_team_handler))
}
