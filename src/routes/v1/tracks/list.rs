//! Route for public `GET /api/v1/tracks`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::tracks::list_tracks_handler;
use crate::state::AppState;

/// Registers `GET /`.
pub fn router() -> Router<AppState> {
    Router::new().route("/", get(list_tracks_handler))
}
