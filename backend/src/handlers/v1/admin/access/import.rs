//! Bulk import participant emails handler (`POST /api/v1/admin/access/import`).

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::dto::v1::admin::access::ImportAccessRequest;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::extractors::ValidatedJson;
use crate::services::v1::admin::access as access_service;
use crate::state::AppState;

/// Bulk-imports up to 1,000 `PARTICIPANT` emails into the allowlist (`OC` or `ADMIN`).
pub async fn import_access_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedJson(payload): ValidatedJson<ImportAccessRequest>,
) -> AppResult<impl IntoResponse> {
    let body = access_service::import_access(&state, &auth, payload).await?;
    Ok((StatusCode::OK, Json(body)))
}
