//! Route definition for `GET /api/v1/sponsors/{sponsor_id}`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::sponsors::get_public_sponsor_handler;
use crate::state::AppState;

/// Registers `GET /{sponsor_id}`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{sponsor_id}", get(get_public_sponsor_handler))
}
