//! Current authenticated user handler (`GET /api/v1/auth/me`).

use axum::Json;
use axum::http::header::CACHE_CONTROL;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::IntoResponse;

use crate::dto::v1::auth::{MeResponse, UserDto};
use crate::middleware::auth::AuthContext;

/// Returns the currently authenticated user's profile and active role.
pub async fn me_handler(auth: AuthContext) -> impl IntoResponse {
    let mut headers = HeaderMap::new();
    headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));

    let body = MeResponse {
        user: UserDto::from(&auth.user),
        role: auth.role,
        sponsor_id: auth.sponsor_id,
    };

    (StatusCode::OK, headers, Json(body))
}
