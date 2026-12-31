//! Route definition for `POST /api/v1/admin/access/{access_id}/revoke`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::admin::access::revoke_access_handler;
use crate::state::AppState;

/// Registers `POST /{access_id}/revoke` under `/api/v1/admin/access`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{access_id}/revoke", post(revoke_access_handler))
}
