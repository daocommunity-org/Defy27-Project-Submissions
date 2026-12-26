//! Route definition for `POST /api/v1/admin/sponsors`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::admin::sponsors::create_sponsor_handler;
use crate::state::AppState;

/// Registers `POST /` under `/api/v1/admin/sponsors`.
pub fn router() -> Router<AppState> {
    Router::new().route("/", post(create_sponsor_handler))
}
