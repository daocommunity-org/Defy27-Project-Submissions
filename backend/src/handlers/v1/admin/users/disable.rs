//! Handler for `POST /api/v1/admin/users/{user_id}/disable`.

use axum::Json;
use axum::extract::State;
use uuid::Uuid;

use crate::dto::v1::admin::users::AdminUserStatusDto;
use crate::dto::v1::common::ReasonRequest;
use crate::errors::AppResult;
use crate::middleware::extractors::{ValidatedJson, ValidatedPath};
use crate::middleware::rbac::AdminUser;
use crate::services::v1::admin::users::disable_user;
use crate::state::AppState;

/// Disables a user account and revokes all active sessions (root `ADMIN` only).
pub async fn disable_user_handler(
    State(state): State<AppState>,
    AdminUser(auth): AdminUser,
    ValidatedPath(user_id): ValidatedPath<Uuid>,
    ValidatedJson(req): ValidatedJson<ReasonRequest>,
) -> AppResult<Json<AdminUserStatusDto>> {
    let dto = disable_user(&state, &auth, user_id, req).await?;
    Ok(Json(dto))
}
