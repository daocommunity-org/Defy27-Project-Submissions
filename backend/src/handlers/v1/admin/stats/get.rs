//! Handler for `GET /api/v1/admin/stats`.

use axum::Json;
use axum::extract::State;

use crate::dto::v1::admin::stats::AdminStatsResponse;
use crate::errors::AppResult;
use crate::middleware::rbac::OcOrAdminUser;
use crate::services::v1::admin::stats::get_admin_stats;
use crate::state::AppState;

/// Returns live role-scoped hackathon counts for `OC` and root `ADMIN`.
pub async fn get_admin_stats_handler(
    State(state): State<AppState>,
    OcOrAdminUser(auth): OcOrAdminUser,
) -> AppResult<Json<AdminStatsResponse>> {
    let response = get_admin_stats(&state, auth.role).await?;
    Ok(Json(response))
}
