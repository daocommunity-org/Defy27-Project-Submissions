//! Handler for `GET /api/v1/users/me`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::services::v1::users::get_my_profile;
use crate::state::AppState;

/// Returns the authenticated user's profile, role, and optional sponsor organization.
pub async fn get_my_profile_handler(
    State(state): State<AppState>,
    auth: AuthContext,
) -> AppResult<impl IntoResponse> {
    let dto = get_my_profile(&state, &auth).await?;
    Ok((StatusCode::OK, Json(dto)))
}
