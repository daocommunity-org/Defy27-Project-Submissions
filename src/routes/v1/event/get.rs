//! Route definition for `GET /api/v1/event`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::event::get_event_handler;
use crate::state::AppState;

/// Registers `GET /` returning public event settings and phase state.
pub fn router() -> Router<AppState> {
    Router::new().route("/", get(get_event_handler))
}
