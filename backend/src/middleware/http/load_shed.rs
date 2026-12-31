//! Global in-flight concurrency cap returning `503 SERVICE_UNAVAILABLE` when saturated.

use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, RETRY_AFTER};
use axum::http::{HeaderValue, Method};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::errors::AppError;
use crate::state::AppState;

/// Caps concurrent in-flight requests using `state.in_flight_semaphore` (skipping `GET`/`HEAD` health probes).
///
/// When saturated, fails fast with `503 SERVICE_UNAVAILABLE`, `Cache-Control: no-store`, and
/// `Retry-After: 1` so excess bursts shed cleanly before exhausting memory or PostgreSQL connections.
pub async fn load_shed_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path();
    if matches!(*req.method(), Method::GET | Method::HEAD)
        && matches!(path, "/health" | "/api/v1/health")
    {
        return next.run(req).await;
    }

    let Ok(_permit) = state.in_flight_semaphore.clone().try_acquire_owned() else {
        let mut response =
            AppError::ServiceUnavailable("server is temporarily overloaded; please retry".into())
                .into_response();
        response
            .headers_mut()
            .insert(RETRY_AFTER, HeaderValue::from_static("1"));
        response
            .headers_mut()
            .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
        return response;
    };

    next.run(req).await
}
