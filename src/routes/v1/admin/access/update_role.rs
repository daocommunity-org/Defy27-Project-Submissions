//! Route definition for `PATCH /api/v1/admin/access/{access_id}`.

use axum::Router;
use axum::routing::patch;

use crate::handlers::v1::admin::access::update_access_role_handler;
use crate::state::AppState;

/// Registers `PATCH /{access_id}` under `/api/v1/admin/access`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{access_id}", patch(update_access_role_handler))
}
