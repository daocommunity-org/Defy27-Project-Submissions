//! Handler for `PATCH /api/v1/admin/event`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::dto::v1::admin::event::UpdateEventSettingsRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::ValidatedJson;
use crate::services::v1::admin::event::update_event_settings;
use crate::state::AppState;

/// Initializes or partially updates singleton `event_settings` (root `ADMIN` only).
pub async fn update_event_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(req): ValidatedJson<UpdateEventSettingsRequest>,
) -> AppResult<impl IntoResponse> {
    let dto = update_event_settings(&state, &auth, req).await?;
    Ok((StatusCode::OK, Json(dto)))
}
