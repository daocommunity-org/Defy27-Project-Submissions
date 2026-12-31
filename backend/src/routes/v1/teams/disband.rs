//! Route definition for `DELETE /api/v1/teams/{team_id}`.

use axum::Router;
use axum::routing::delete;

use crate::handlers::v1::teams::disband_team_handler;
use crate::state::AppState;

/// Registers `DELETE /{team_id}` for leader team disbanding.
pub fn router() -> Router<AppState> {
    Router::new().route("/{team_id}", delete(disband_team_handler))
}
