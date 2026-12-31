//! Route definition for `GET /api/v1/sponsors`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::sponsors::list_public_sponsors_handler;
use crate::state::AppState;

/// Registers `GET /`.
pub fn router() -> Router<AppState> {
    Router::new().route("/", get(list_public_sponsors_handler))
}
