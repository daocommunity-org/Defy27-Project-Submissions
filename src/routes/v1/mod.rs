//! API v1 route aggregation.

pub mod admin;
pub mod auth;
pub mod event;
pub mod health;
pub mod root;

use axum::Router;

use crate::state::AppState;

/// Aggregates all v1 routes into a single router.
pub fn router(state: &AppState) -> Router<AppState> {
    Router::new()
        .merge(root::router())
        .merge(health::router())
        .nest("/auth", auth::router(state))
        .nest("/event", event::router())
        .nest("/admin", admin::router(state))
}
