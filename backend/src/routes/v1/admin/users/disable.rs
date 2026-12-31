//! Route definition for `POST /api/v1/admin/users/{user_id}/disable`.

use axum::Router;
use axum::routing::post;

use crate::handlers::v1::admin::users::disable_user_handler;
use crate::state::AppState;

/// Registers `POST /{user_id}/disable`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{user_id}/disable", post(disable_user_handler))
}
