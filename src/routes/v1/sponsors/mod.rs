//! Public sponsor directory route composition (`/api/v1/sponsors`).

pub mod get;
pub mod list;

use axum::Router;
use axum::http::HeaderValue;
use axum::http::header::CACHE_CONTROL;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::state::AppState;

/// Composes public `/api/v1/sponsors` routes with `Cache-Control: no-store`.
pub fn router() -> Router<AppState> {
    Router::new()
        .merge(list::router())
        .merge(get::router())
        .layer(SetResponseHeaderLayer::if_not_present(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
}
