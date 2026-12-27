//! Route for `DELETE /api/v1/admin/tracks/{track_id}`.

use axum::Router;
use axum::routing::delete;

use crate::handlers::v1::admin::tracks::delete_track_handler;
use crate::state::AppState;

/// Registers `DELETE /{track_id}`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{track_id}", delete(delete_track_handler))
}
