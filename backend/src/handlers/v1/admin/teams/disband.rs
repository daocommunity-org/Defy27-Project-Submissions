//! Handler for `DELETE /api/v1/admin/teams/{team_id}`.

use axum::extract::State;
use axum::http::StatusCode;
use uuid::Uuid;

use crate::dto::v1::common::ReasonRequest;
use crate::errors::AppResult;
use crate::middleware::extractors::{ValidatedJson, ValidatedPath};
use crate::middleware::rbac::AdminUser;
use crate::services::v1::admin::teams::admin_disband_team;
use crate::state::AppState;

/// Emergency force-disband for a team (root `ADMIN` only).
pub async fn admin_disband_team_handler(
    State(state): State<AppState>,
    AdminUser(auth): AdminUser,
    ValidatedPath(team_id): ValidatedPath<Uuid>,
    ValidatedJson(req): ValidatedJson<ReasonRequest>,
) -> AppResult<StatusCode> {
    admin_disband_team(&state, &auth, team_id, req).await?;
    Ok(StatusCode::NO_CONTENT)
}
