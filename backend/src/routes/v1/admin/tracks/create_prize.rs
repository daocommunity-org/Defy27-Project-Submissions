//! Route for `POST /api/v1/admin/tracks/{track_id}/prizes`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::admin::tracks::create_track_prize_handler;
use crate::state::AppState;

/// Registers `POST /{track_id}/prizes`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{track_id}/prizes", post(create_track_prize_handler))
}
