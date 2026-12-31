//! Route definition for `POST /api/v1/admin/users/{user_id}/enable`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::admin::users::enable_user_handler;
use crate::state::AppState;

/// Registers `POST /{user_id}/enable`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{user_id}/enable", post(enable_user_handler))
}
