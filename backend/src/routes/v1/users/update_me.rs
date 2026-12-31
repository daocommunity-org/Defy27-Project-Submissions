//! Route for `PATCH /api/v1/users/me`.

use axum::Router;
use axum::routing::patch;

use crate::handlers::v1::users::update_my_profile_handler;
use crate::state::AppState;

/// Registers `PATCH /me`.
pub fn router() -> Router<AppState> {
    Router::new().route("/me", patch(update_my_profile_handler))
}
