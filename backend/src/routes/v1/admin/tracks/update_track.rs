//! Route for `PATCH /api/v1/admin/tracks/{track_id}`.

use axum::Router;
use axum::routing::patch;

use crate::handlers::v1::admin::tracks::update_track_handler;
use crate::state::AppState;

/// Registers `PATCH /{track_id}`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{track_id}", patch(update_track_handler))
}
