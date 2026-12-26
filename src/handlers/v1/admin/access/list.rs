//! List allowlist entries handler (`GET /api/v1/admin/access`).

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::dto::v1::admin::access::ListAccessQuery;
use crate::errors::AppResult;
use crate::middleware::auth::AuthContext;
use crate::middleware::validated_query::ValidatedQuery;
use crate::services::admin::access as access_service;
use crate::state::AppState;

/// Lists allowlist entries scoped by the caller's role (`OC` or `ADMIN`).
pub async fn list_access_handler(
    State(state): State<AppState>,
    auth: AuthContext,
    ValidatedQuery(query): ValidatedQuery<ListAccessQuery>,
) -> AppResult<impl IntoResponse> {
    let body = access_service::list_access(&state, &auth, query).await?;
    Ok((StatusCode::OK, Json(body)))
}
