//! Update sponsor organization handler (`PATCH /api/v1/admin/sponsors/{sponsorId}`).

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::dto::v1::admin::sponsors::UpdateSponsorRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::validate::ValidatedJson;
use crate::middleware::validated_path::ValidatedPath;
use crate::services::admin::sponsors as sponsors_service;
use crate::state::AppState;

/// Partially updates a sponsor organization (`ADMIN` only, CSRF-protected).
pub async fn update_sponsor_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedPath(sponsor_id): ValidatedPath<Uuid>,
    ValidatedJson(payload): ValidatedJson<UpdateSponsorRequest>,
) -> AppResult<impl IntoResponse> {
    let body = sponsors_service::update_sponsor(&state, &auth, sponsor_id, payload).await?;
    Ok((StatusCode::OK, Json(body)))
}
