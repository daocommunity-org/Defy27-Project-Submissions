//! API v1 route aggregation.

pub mod admin;
pub mod auth;
pub mod event;
pub mod health;
pub mod media;
pub mod projects;
pub mod root;
pub mod showcase;
pub mod sponsor;
pub mod sponsors;
pub mod teams;
pub mod tracks;
pub mod users;

use axum::Router;

use crate::state::AppState;

/// Aggregates all standard v1 routes (capped at the `1 MiB` global body limit).
///
/// Media upload routes ([`media::router`]) are mounted separately in
/// `crate::routes::create_router` so they receive dedicated `6 MiB` / `52 MiB` limits.
pub fn router(state: &AppState) -> Router<AppState> {
    Router::new()
        .merge(root::router())
        .merge(health::router())
        .nest("/auth", auth::router(state))
        .nest("/event", event::router(state))
        .nest("/projects", projects::router(state))
        .nest("/showcase", showcase::router(state))
        .nest("/sponsor", sponsor::router(state))
        .nest("/sponsors", sponsors::router(state))
        .nest("/teams", teams::router(state))
        .nest("/tracks", tracks::router(state))
        .nest("/users", users::router(state))
        .nest("/admin", admin::router(state))
}
