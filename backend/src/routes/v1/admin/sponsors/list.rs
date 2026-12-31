//! Route definition for `GET /api/v1/admin/sponsors`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::admin::sponsors::list_sponsors_handler;
use crate::state::AppState;

/// Registers `GET /` under `/api/v1/admin/sponsors`.
pub fn router() -> Router<AppState> {
    Router::new().route("/", get(list_sponsors_handler))
}
