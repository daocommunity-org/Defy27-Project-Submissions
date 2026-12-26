//! Route definition for `PATCH /api/v1/admin/access/{access_id}/email`.

use axum::Router;
use axum::routing::patch;

use crate::handlers::v1::admin::access::update_access_email_handler;
use crate::state::AppState;

/// Registers `PATCH /{access_id}/email` under `/api/v1/admin/access`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{access_id}/email", patch(update_access_email_handler))
}
