//! Route definition for `POST /api/v1/admin/access/import`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::admin::access::import_access_handler;
use crate::state::AppState;

/// Registers `POST /import` under `/api/v1/admin/access`.
pub fn router() -> Router<AppState> {
    Router::new().route("/import", post(import_access_handler))
}
