//! Route definition for `POST /api/v1/admin/access/{access_id}/restore`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::admin::access::restore_access_handler;
use crate::state::AppState;

/// Registers `POST /{access_id}/restore` under `/api/v1/admin/access`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{access_id}/restore", post(restore_access_handler))
}
