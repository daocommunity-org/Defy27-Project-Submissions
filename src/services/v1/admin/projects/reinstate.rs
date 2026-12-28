//! Reinstates a disqualified project back to `SUBMITTED` or `DRAFT` (root `ADMIN` only).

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
use crate::services::v1::admin::projects::get_admin_project_with_conn;
use crate::state::AppState;

/// Clears disqualification state and restores status to `SUBMITTED` (if `submitted_at` is set) or `DRAFT`.
///
/// Lock serialization relies on `reverify_actor_role` locking the singleton `admin_login_allowlist` row.
pub async fn reinstate_project(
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

    let txn = state.db.begin().await?;

    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;

    let target = projects_repo::find_project_by_id_for_update(&txn, project_id)
        .await?
        .ok_or_else(|| AppError::NotFound("project not found".to_string()))?;

    if target.status != ProjectStatus::Disqualified {
        return Err(AppError::Conflict(
            "project is not disqualified".to_string(),
        ));
    }

    let now = Utc::now().fixed_offset();

    let restored_status = if target.submitted_at.is_some() {
        ProjectStatus::Submitted
    } else {
        ProjectStatus::Draft
    };

    let mut active: projects::ActiveModel = target.into();
    active.status = Set(restored_status);
    active.disqualified_at = Set(None);
    active.disqualification_reason = Set(None);
    active.updated_at = Set(now);
    active.updated_by = Set(Some(auth.user.id));

    let updated = projects_repo::update_project(&txn, active).await?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "PROJECT_REINSTATED",
        "project",
        Some(updated.id),
        Some(reason),
        json!({
            "restoredStatus": restored_status,
        }),
    )
    .await?;

    let detail = get_admin_project_with_conn(&txn, project_id).await?;
    txn.commit().await?;
    Ok(detail)
}
