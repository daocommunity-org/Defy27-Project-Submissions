//! Health check handler for API v1.

use axum::Json;
use axum::http::StatusCode;
use serde_json::{Value, json};

/// Handles `GET /health` and returns `200 OK` with `{"status": "ok"}`.
pub async fn health_handler() -> (StatusCode, Json<Value>) {
    (StatusCode::OK, Json(json!({ "status": "ok" })))
}
