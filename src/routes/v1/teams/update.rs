//! Route definition for `PATCH /api/v1/teams/{team_id}`.

use axum::Router;
use axum::routing::patch;

use crate::handlers::v1::teams::update_team_handler;
use crate::state::AppState;

/// Registers `PATCH /{team_id}` for leader team updates.
pub fn router() -> Router<AppState> {
    Router::new().route("/{team_id}", patch(update_team_handler))
}
