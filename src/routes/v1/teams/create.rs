//! Route definition for `POST /api/v1/teams`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::teams::create_team_handler;
use crate::state::AppState;

/// Registers `POST /` for creating a team.
pub fn router() -> Router<AppState> {
    Router::new().route("/", post(create_team_handler))
}
