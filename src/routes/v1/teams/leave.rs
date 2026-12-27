//! Route definition for `POST /api/v1/teams/leave`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::teams::leave_team_handler;
use crate::state::AppState;

/// Registers `POST /leave` for leaving the caller's current team.
pub fn router() -> Router<AppState> {
    Router::new().route("/leave", post(leave_team_handler))
}
