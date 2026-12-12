//! Authentication route aggregation for API v1.

pub mod csrf;
pub mod google_callback;
pub mod google_start;
pub mod logout;
pub mod logout_all;
pub mod me;

use axum::Router;

use crate::state::AppState;

/// Aggregates all v1 auth routes (`/auth/*`).
pub fn router() -> Router<AppState> {
    Router::new()
        .merge(google_start::router())
        .merge(google_callback::router())
        .merge(me::router())
        .merge(csrf::router())
        .merge(logout::router())
        .merge(logout_all::router())
}
