//! Lightweight Axum oneshot HTTP helpers for integration tests.

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

/// Sends a single HTTP request into `app` without binding a TCP socket.
pub async fn send(app: Router, req: Request<Body>) -> (StatusCode, HeaderMap, String) {
    let response = app.oneshot(req).await.expect("router oneshot failed");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("failed to collect response body")
        .to_bytes();
    let body = String::from_utf8(bytes.to_vec()).expect("response body is not valid UTF-8");
    (status, headers, body)
}

/// Parses a JSON response body string into [`serde_json::Value`].
pub fn parse_json(body: &str) -> Value {
    serde_json::from_str(body).expect("response body is not valid JSON")
}
