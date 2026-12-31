//! Handler for `GET /api/v1/admin/teams`.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::dto::v1::admin::teams::ListAdminTeamsQuery;
use crate::errors::AppResult;
use crate::middleware::extractors::ValidatedQuery;
use crate::services::v1::admin::teams::list_admin_teams;
use crate::state::AppState;

/// Lists all teams with join codes, full member profiles, and audit columns (`OC`/`ADMIN`).
pub async fn list_admin_teams_handler(
    State(state): State<AppState>,
    ValidatedQuery(query): ValidatedQuery<ListAdminTeamsQuery>,
) -> AppResult<impl IntoResponse> {
    let dto = list_admin_teams(&state, query).await?;
    Ok((StatusCode::OK, Json(dto)))
}
