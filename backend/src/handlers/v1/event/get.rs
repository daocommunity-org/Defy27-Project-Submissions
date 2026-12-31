//! Handler for `GET /api/v1/event`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::errors::AppResult;
use crate::services::v1::event::get_event_settings;
use crate::state::AppState;

/// Returns public event settings and server-computed countdown/lock state.
pub async fn get_event_handler(State(state): State<AppState>) -> AppResult<impl IntoResponse> {
    let dto = get_event_settings(&state).await?;
    Ok((StatusCode::OK, Json(dto)))
}
