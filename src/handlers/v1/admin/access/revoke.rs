//! Revoke allowlist entry handler (`POST /api/v1/admin/access/{accessId}/revoke`).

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

/// Soft-revokes an allowlist entry and invalidates its active sessions immediately.
pub async fn revoke_access_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedPath(access_id): ValidatedPath<Uuid>,
    ValidatedJson(payload): ValidatedJson<ReasonRequest>,
) -> AppResult<impl IntoResponse> {
    let body = access_service::revoke_access(&state, &auth, access_id, payload).await?;
    Ok((StatusCode::OK, Json(body)))
}
