//! Update unbound allowlist email handler (`PATCH /api/v1/admin/access/{accessId}/email`).

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;

use crate::dto::v1::admin::access::UpdateAccessEmailRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::validate::ValidatedJson;
use crate::middleware::validated_path::ValidatedPath;
use crate::services::admin::access as access_service;
use crate::state::AppState;

/// Corrects the email on an unbound (`user_id IS NULL`) active allowlist entry.
pub async fn update_access_email_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedPath(access_id): ValidatedPath<Uuid>,
    ValidatedJson(payload): ValidatedJson<UpdateAccessEmailRequest>,
) -> AppResult<impl IntoResponse> {
    let body = access_service::update_access_email(&state, &auth, access_id, payload).await?;
    Ok((StatusCode::OK, Json(body)))
}
