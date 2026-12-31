//! Route for `POST /api/v1/admin/tracks`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::admin::tracks::create_track_handler;
use crate::state::AppState;

/// Registers `POST /`.
pub fn router() -> Router<AppState> {
    Router::new().route("/", post(create_track_handler))
}
