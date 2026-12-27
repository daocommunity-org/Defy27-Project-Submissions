//! Route for public `GET /api/v1/tracks/{track_id}`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::tracks::get_track_handler;
use crate::state::AppState;

/// Registers `GET /{track_id}`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{track_id}", get(get_track_handler))
}
