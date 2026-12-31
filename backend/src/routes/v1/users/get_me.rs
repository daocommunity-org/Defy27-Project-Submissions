//! Route for `GET /api/v1/users/me`.

use axum::Router;
use axum::routing::get;

use crate::handlers::v1::users::get_my_profile_handler;
use crate::state::AppState;

/// Registers `GET /me`.
pub fn router() -> Router<AppState> {
    Router::new().route("/me", get(get_my_profile_handler))
}
