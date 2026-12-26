//! Restore allowlist entry handler (`POST /api/v1/admin/access/{accessId}/restore`).

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::dto::v1::admin::access::ReasonRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::validate::ValidatedJson;
use crate::middleware::validated_path::ValidatedPath;
use crate::services::admin::access as access_service;
use crate::state::AppState;

/// Restores a soft-revoked allowlist entry (old sessions remain invalid).
pub async fn restore_access_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedPath(access_id): ValidatedPath<Uuid>,
    ValidatedJson(payload): ValidatedJson<ReasonRequest>,
) -> AppResult<impl IntoResponse> {
    let body = access_service::restore_access(&state, &auth, access_id, payload).await?;
    Ok((StatusCode::OK, Json(body)))
}
