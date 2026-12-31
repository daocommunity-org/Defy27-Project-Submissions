//! Route for `PATCH /api/v1/admin/tracks/{track_id}/prizes/{prize_id}`.

use axum::Router;
use axum::routing::patch;

use crate::handlers::v1::admin::tracks::update_track_prize_handler;
use crate::state::AppState;

/// Registers `PATCH /{track_id}/prizes/{prize_id}`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/{track_id}/prizes/{prize_id}",
        patch(update_track_prize_handler),
    )
}
