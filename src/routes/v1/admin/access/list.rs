//! Route definition for `GET /api/v1/admin/access`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::admin::access::list_access_handler;
use crate::state::AppState;

/// Registers `GET /` under `/api/v1/admin/access`.
pub fn router() -> Router<AppState> {
    Router::new().route("/", get(list_access_handler))
}
