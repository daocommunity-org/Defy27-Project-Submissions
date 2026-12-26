//! Create allowlist entry handler (`POST /api/v1/admin/access`).

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::dto::v1::admin::access::CreateAccessRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::ValidatedJson;
use crate::services::v1::admin::access as access_service;
use crate::state::AppState;

/// Adds a single email + role (and required `sponsorId` for `SPONSOR`) to the allowlist.
pub async fn create_access_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<CreateAccessRequest>,
) -> AppResult<impl IntoResponse> {
    let body = access_service::create_access(&state, &auth, payload).await?;
    Ok((StatusCode::CREATED, Json(body)))
}
