//! Route definition for `GET /api/v1/admin/sponsors/{sponsor_id}`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::admin::sponsors::get_sponsor_handler;
use crate::state::AppState;

/// Registers `GET /{sponsor_id}` under `/api/v1/admin/sponsors`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{sponsor_id}", get(get_sponsor_handler))
}
