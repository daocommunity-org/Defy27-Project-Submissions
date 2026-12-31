//! Global `tower::ServiceBuilder` + `tower-http` middleware stack.

use std::time::Duration;

use axum::Router;
use axum::http::{HeaderName, HeaderValue, Method, StatusCode, header};
use axum::middleware::{from_fn, from_fn_with_state};
use tower::ServiceBuilder;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::timeout::TimeoutLayer;

use crate::middleware::http::body_limits::MAX_GLOBAL_BODY_BYTES;
use crate::middleware::http::error_response::format_error_response;
use crate::middleware::http::load_shed::load_shed_middleware;
use crate::middleware::http::sanitize_request_id::sanitize_request_id;
use crate::state::AppState;

const REQUEST_TIMEOUT_SECS: u64 = 30;

/// Attaches the production `tower-http` middleware stack with the standard `1 MiB` global body limit.
pub fn apply_http_layers(router: Router, state: AppState) -> Router {
    apply_http_layers_with_body_limit(router, state, MAX_GLOBAL_BODY_BYTES)
}

/// Attaches the production `tower-http` middleware stack with an explicit outer body limit.
pub fn apply_http_layers_with_body_limit(
    router: Router,
    state: AppState,
    max_body_bytes: usize,
) -> Router {
    let x_request_id = HeaderName::from_static("x-request-id");
    let x_csrf_token = HeaderName::from_static("x-csrf-token");
    let if_match = HeaderName::from_static("if-match");
    let idempotency_key = HeaderName::from_static("idempotency-key");
    let etag = HeaderName::from_static("etag");
    let retry_after = HeaderName::from_static("retry-after");
    let x_ratelimit_limit = HeaderName::from_static("x-ratelimit-limit");
    let x_ratelimit_remaining = HeaderName::from_static("x-ratelimit-remaining");
    let x_ratelimit_reset = HeaderName::from_static("x-ratelimit-reset");
    let content_disposition = HeaderName::from_static("content-disposition");
    let x_export_truncated = HeaderName::from_static("x-export-truncated");

    let trusted_origin = state.config.frontend_origin.trim_end_matches('/');
    let cors_origin = HeaderValue::from_str(trusted_origin)
        .expect("FRONTEND_ORIGIN must be a valid HTTP header value");

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list([cors_origin]))
        .allow_credentials(true)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::CONTENT_TYPE,
            x_csrf_token,
            if_match,
            idempotency_key,
        ])
        .expose_headers([
            x_request_id.clone(),
            etag,
            retry_after,
            x_ratelimit_limit,
            x_ratelimit_remaining,
            x_ratelimit_reset,
            content_disposition,
            x_export_truncated,
        ]);

    let outer_layers = ServiceBuilder::new()
        .layer(from_fn(sanitize_request_id))
        .layer(SetRequestIdLayer::new(
            x_request_id.clone(),
            MakeRequestUuid,
        ))
        .layer(PropagateRequestIdLayer::new(x_request_id))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("x-content-type-options"),
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("x-frame-options"),
            HeaderValue::from_static("DENY"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("referrer-policy"),
            HeaderValue::from_static("no-referrer"),
        ))
        .layer(cors);

    router
        .layer(RequestBodyLimitLayer::new(max_body_bytes))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(REQUEST_TIMEOUT_SECS),
        ))
        .layer(from_fn_with_state(state.clone(), load_shed_middleware))
        .layer(from_fn_with_state(state, format_error_response))
        .layer(outer_layers)
}
