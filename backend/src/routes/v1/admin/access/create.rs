//! Route definition for `POST /api/v1/admin/access`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::admin::access::create_access_handler;
use crate::state::AppState;

/// Registers `POST /` under `/api/v1/admin/access`.
pub fn router() -> Router<AppState> {
    Router::new().route("/", post(create_access_handler))
}
