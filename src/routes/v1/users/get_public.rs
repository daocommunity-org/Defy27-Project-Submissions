//! Route for public `GET /api/v1/users/{user_id}`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::users::get_public_profile_handler;
use crate::state::AppState;

/// Registers `GET /{user_id}`.
pub fn router() -> Router<AppState> {
    Router::new().route("/{user_id}", get(get_public_profile_handler))
}
