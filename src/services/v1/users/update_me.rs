//! Updates the authenticated user's own profile (`PATCH /api/v1/users/me`).

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;

use crate::dto::v1::users::{MyProfileDto, UpdateMyProfileRequest};
use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::models::users;
use crate::repositories::auth as auth_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::services::v1::users::resolve_sponsor_summary;
use crate::state::AppState;
use crate::utils::validation::{normalize_optional_http_url, validate_trimmed_required};

fn parse_optional_url(
    raw: Option<Option<String>>,
    field: &str,
    fields: &mut Vec<FieldError>,
) -> Option<Option<String>> {
    match raw {
        None => None,
        Some(None) => Some(None),
        Some(Some(val)) => match normalize_optional_http_url(Some(val), field) {
            Ok(normalized) => Some(normalized),
            Err(AppError::ValidationFailed {
                fields: err_fields, ..
            }) => {
                fields.extend(err_fields);
                None
            }
            Err(_) => None,
        },
    }
}

/// Partially updates the authenticated user's profile (`ADMIN`, `OC`, `SPONSOR`, or `PARTICIPANT`).
///
/// Serializes concurrent updates with `FOR UPDATE` row locking on `users`, re-verifies live role
/// inside the transaction, updates `updated_at`/`updated_by`, and records `USER_PROFILE_UPDATED`.
pub async fn update_my_profile(
    state: &AppState,
    auth: &AuthContext,
    req: UpdateMyProfileRequest,
) -> AppResult<MyProfileDto> {
    if req.display_name.is_none()
        && req.avatar_url.is_none()
        && req.github_url.is_none()
        && req.linkedin_url.is_none()
    {
        return Err(AppError::ValidationFailed {
            message: "At least one update field must be provided".to_string(),
            fields: vec![FieldError {
                path: "__all__".to_string(),
                code: "empty_update".to_string(),
                message: "Provide displayName, avatarUrl, githubUrl, or linkedinUrl".to_string(),
            }],
        });
    }

    let mut fields = Vec::new();
    let next_display_name =
        validate_trimmed_required(req.display_name, "displayName", 100, &mut fields);
    let next_avatar_url = parse_optional_url(req.avatar_url, "avatarUrl", &mut fields);
    let next_github_url = parse_optional_url(req.github_url, "githubUrl", &mut fields);
    let next_linkedin_url = parse_optional_url(req.linkedin_url, "linkedinUrl", &mut fields);

    if !fields.is_empty() {
        return Err(AppError::ValidationFailed {
            message: "Invalid profile update payload".to_string(),
            fields,
        });
    }

    let txn = state.db.begin().await?;
    let live_role = reverify_actor_role(
        &txn,
        auth,
        &[
            PlatformRole::Admin,
            PlatformRole::Oc,
            PlatformRole::Sponsor,
            PlatformRole::Participant,
        ],
    )
    .await?;
    let now = Utc::now().fixed_offset();

    let existing = auth_repo::find_user_by_id_for_update(&txn, auth.user.id)
        .await?
        .filter(|u| u.disabled_at.is_none())
        .ok_or(AppError::Unauthenticated)?;

    let mut changed_fields: Vec<&'static str> = Vec::new();
    let mut active: users::ActiveModel = existing.into();

    if let Some(display_name) = next_display_name {
        active.display_name = Set(display_name);
        changed_fields.push("displayName");
    }
    if let Some(avatar_url) = next_avatar_url {
        active.avatar_url = Set(avatar_url);
        changed_fields.push("avatarUrl");
    }
    if let Some(github_url) = next_github_url {
        active.github_url = Set(github_url);
        changed_fields.push("githubUrl");
    }
    if let Some(linkedin_url) = next_linkedin_url {
        active.linkedin_url = Set(linkedin_url);
        changed_fields.push("linkedinUrl");
    }

    active.updated_at = Set(now);
    active.updated_by = Set(Some(auth.user.id));

    let updated = auth_repo::update_user(&txn, active).await?;

    let live_sponsor_id = if live_role == PlatformRole::Sponsor {
        let allowlist_id = auth.session.allowlist_id.ok_or(AppError::Unauthenticated)?;
        let entry = auth_repo::find_allowlist_by_id(&txn, allowlist_id)
            .await?
            .ok_or(AppError::Unauthenticated)?;
        entry.sponsor_id
    } else {
        None
    };

    let sponsor = resolve_sponsor_summary(&txn, live_role, live_sponsor_id).await?;
    if live_role == PlatformRole::Sponsor && sponsor.is_none() {
        return Err(AppError::Unauthenticated);
    }

    record_audit(
        &txn,
        Some(auth.user.id),
        "USER_PROFILE_UPDATED",
        "users",
        Some(updated.id),
        None,
        json!({ "changedFields": changed_fields }),
    )
    .await?;

    txn.commit().await?;

    Ok(MyProfileDto {
        id: updated.id,
        email: updated.email,
        display_name: updated.display_name,
        avatar_url: updated.avatar_url,
        github_url: updated.github_url,
        linkedin_url: updated.linkedin_url,
        role: live_role,
        sponsor,
        created_at: updated.created_at,
        updated_at: updated.updated_at,
    })
}
