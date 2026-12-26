//! List sponsor organizations handler (`GET /api/v1/admin/sponsors`).

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::dto::v1::admin::sponsors::ListSponsorsQuery;
use crate::errors::AppResult;
use crate::middleware::validated_query::ValidatedQuery;
use crate::services::admin::sponsors as sponsors_service;
use crate::state::AppState;

/// Lists sponsor organizations with optional search and pagination (`OC` and `ADMIN`).
pub async fn list_sponsors_handler(
    State(state): State<AppState>,
    ValidatedQuery(query): ValidatedQuery<ListSponsorsQuery>,
) -> AppResult<impl IntoResponse> {
    let body = sponsors_service::list_sponsors(&state, query).await?;
    Ok((StatusCode::OK, Json(body)))
}
