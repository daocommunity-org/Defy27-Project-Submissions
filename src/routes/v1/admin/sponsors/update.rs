//! Route definition for `PATCH /api/v1/admin/sponsors/{sponsor_id}`.

use axum::Router;
use axum::routing::patch;

use crate::handlers::v1::admin::sponsors::update_sponsor_handler;
use crate::state::AppState;

/// Registers `PATCH /{sponsor_id}` under `/api/v1/admin/sponsors`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{sponsor_id}", patch(update_sponsor_handler))
}
