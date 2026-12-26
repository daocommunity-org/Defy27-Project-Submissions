//! Update allowlist role handler (`PATCH /api/v1/admin/access/{accessId}`).

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::dto::v1::admin::access::UpdateAccessRoleRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::validate::ValidatedJson;
use crate::middleware::validated_path::ValidatedPath;
use crate::services::admin::access as access_service;
use crate::state::AppState;

/// Changes an allowlist entry's role (`ADMIN` only) and revokes active sessions.
pub async fn update_access_role_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedPath(access_id): ValidatedPath<Uuid>,
    ValidatedJson(payload): ValidatedJson<UpdateAccessRoleRequest>,
) -> AppResult<impl IntoResponse> {
    let body = access_service::update_access_role(&state, &auth, access_id, payload).await?;
    Ok((StatusCode::OK, Json(body)))
}
