//! Disqualifies a project with an audited reason (root `ADMIN` only).

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::admin::projects::AdminProjectDetailDto;
use crate::dto::v1::common::ReasonRequest;
use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::models::enums::{PlatformRole, ProjectStatus};
use crate::models::projects;
use crate::repositories::projects as projects_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::services::v1::admin::projects::get_admin_project;
use crate::state::AppState;

/// Transitions a project to `DISQUALIFIED` (hiding it from sponsor portal and showcase).
pub async fn disqualify_project(
    state: &AppState,
    auth: &AuthContext,
    project_id: Uuid,
    req: ReasonRequest,
) -> AppResult<AdminProjectDetailDto> {
    let reason = req.reason.trim().to_string();
    if reason.is_empty() || reason.contains('\0') {
        return Err(AppError::ValidationFailed {
            message: "Reason is required".to_string(),
            fields: vec![FieldError {
                path: "reason".to_string(),
                code: "invalid".to_string(),
                message: "Must be between 1 and 500 characters without NUL bytes".to_string(),
            }],
        });
    }

    let now = Utc::now().fixed_offset();
    let txn = state.db.begin().await?;

    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;

    let target = projects_repo::find_project_by_id_for_update(&txn, project_id)
        .await?
        .ok_or_else(|| AppError::NotFound("project not found".to_string()))?;

    if target.status == ProjectStatus::Disqualified {
        return Err(AppError::Conflict(
            "project is already disqualified".to_string(),
        ));
    }

    let previous_status = target.status;

    let mut active: projects::ActiveModel = target.into();
    active.status = Set(ProjectStatus::Disqualified);
    active.disqualified_at = Set(Some(now));
    active.disqualification_reason = Set(Some(reason.clone()));
    active.updated_at = Set(now);
    active.updated_by = Set(Some(auth.user.id));

    let updated = projects_repo::update_project(&txn, active).await?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "PROJECT_DISQUALIFIED",
        "project",
        Some(updated.id),
        Some(reason),
        json!({
            "previousStatus": previous_status,
        }),
    )
    .await?;

    txn.commit().await?;
    get_admin_project(state, project_id).await
}
