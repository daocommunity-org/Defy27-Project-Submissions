//! Handler for public `GET /api/v1/users/{user_id}`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedPath;
use crate::services::v1::users::get_public_profile;
use crate::state::AppState;

/// Returns a public-safe user profile (without `email`) by UUID.
pub async fn get_public_profile_handler(
    State(state): State<AppState>,
    ValidatedPath(user_id): ValidatedPath<Uuid>,
) -> AppResult<impl IntoResponse> {
    let dto = get_public_profile(&state, user_id).await?;
    Ok((StatusCode::OK, Json(dto)))
}
