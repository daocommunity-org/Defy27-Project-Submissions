//! Health check handler for API v1.

use axum::http::StatusCode;
use axum::Json;
use serde_json::{json, Value};

/// Handles `GET /health` and returns `200 OK` with `{"status": "ok"}`.
pub async fn health_handler() -> (StatusCode, Json<Value>) {
    (StatusCode::OK, Json(json!({ "status": "ok" })))
}
