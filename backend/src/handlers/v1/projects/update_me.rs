//! Handler for `PATCH /api/v1/projects/me`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::dto::v1::projects::UpdateProjectRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::ValidatedJson;
use crate::services::v1::projects::update_my_project;
use crate::state::AppState;

/// Partially saves the caller's team project with optimistic revision locking.
pub async fn update_my_project_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(req): ValidatedJson<UpdateProjectRequest>,
) -> AppResult<impl IntoResponse> {
    let dto = update_my_project(&state, &auth, req).await?;
    Ok((StatusCode::OK, Json(dto)))
}
