//! Handler for `PATCH /api/v1/users/me`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::dto::v1::users::UpdateMyProfileRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::ValidatedJson;
use crate::services::v1::users::update_my_profile;
use crate::state::AppState;

/// Updates the authenticated user's own profile metadata.
pub async fn update_my_profile_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(req): ValidatedJson<UpdateMyProfileRequest>,
) -> AppResult<impl IntoResponse> {
    let dto = update_my_profile(&state, &auth, req).await?;
    Ok((StatusCode::OK, Json(dto)))
}
