//! API v1 route aggregation.

pub mod health;
pub mod root;

use axum::Router;

/// Aggregates all v1 routes into a single router.
pub fn router() -> Router {
    Router::new()
        .merge(root::router())
        .merge(health::router())
}
