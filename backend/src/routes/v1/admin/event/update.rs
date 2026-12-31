//! Route definition for `PATCH /api/v1/admin/event`.

use axum::Router;
use axum::routing::patch;

use crate::handlers::v1::admin::event::update_event_handler;
use crate::state::AppState;

/// Registers `PATCH /` for updating singleton event settings.
pub fn router() -> Router<AppState> {
    Router::new().route("/", patch(update_event_handler))
}
