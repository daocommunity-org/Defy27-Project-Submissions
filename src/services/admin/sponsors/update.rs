//! Partially updates an existing sponsor organization (`ADMIN` only).

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::admin::sponsors::{SponsorDto, UpdateSponsorRequest};
use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::models::sponsors;
use crate::repositories::sponsors as sponsors_repo;
use crate::services::audit::record_audit;
use crate::services::auth::reverify_actor_role;
use crate::state::AppState;
use crate::utils::db::is_unique_violation;
use crate::utils::validation::validate_http_url;

fn validate_nullable_url(raw: Option<String>, field: &str) -> AppResult<Option<String>> {
    let Some(val) = raw else {
        return Ok(None);
    };
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    validate_http_url(trimmed)
        .map(Some)
        .map_err(|msg| AppError::ValidationFailed {
            message: "Invalid URL".to_string(),
            fields: vec![FieldError {
                path: field.to_string(),
                code: "url".to_string(),
                message: msg.to_string(),
            }],
        })
}

/// Updates a sponsor organization, maintains `updated_at`/`updated_by`, and records `SPONSOR_UPDATED`.
pub async fn update_sponsor(
    state: &AppState,
    auth: &AuthContext,
    sponsor_id: Uuid,
    req: UpdateSponsorRequest,
) -> AppResult<SponsorDto> {
    if req.name.is_none()
        && req.logo_url.is_none()
        && req.description.is_none()
        && req.website_url.is_none()
    {
        return Err(AppError::ValidationFailed {
            message: "At least one field must be provided".to_string(),
            fields: vec![FieldError {
                path: "__all__".to_string(),
                code: "empty_update".to_string(),
                message: "Provide at least one field to update".to_string(),
            }],
        });
    }

    let next_name = match req.name {
        Some(raw) => {
            let trimmed = raw.trim().to_string();
            if trimmed.is_empty() || trimmed.chars().count() > 120 {
                return Err(AppError::ValidationFailed {
                    message: "Invalid sponsor name".to_string(),
                    fields: vec![FieldError {
                        path: "name".to_string(),
                        code: "length".to_string(),
                        message: "Must be between 1 and 120 characters".to_string(),
                    }],
                });
            }
            Some(trimmed)
        }
        None => None,
    };

    let next_logo = match req.logo_url {
        Some(opt) => Some(validate_nullable_url(opt, "logoUrl")?),
        None => None,
    };
    let next_website = match req.website_url {
        Some(opt) => Some(validate_nullable_url(opt, "websiteUrl")?),
        None => None,
    };
    let next_description = match req.description {
        Some(Some(raw)) => {
            let trimmed = raw.trim().to_string();
            if trimmed.chars().count() > 2000 {
                return Err(AppError::ValidationFailed {
                    message: "Invalid description".to_string(),
                    fields: vec![FieldError {
                        path: "description".to_string(),
                        code: "length".to_string(),
                        message: "Must be at most 2000 characters".to_string(),
                    }],
                });
            }
            Some(if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            })
        }
        Some(None) => Some(None),
        None => None,
    };

    let now = Utc::now().fixed_offset();
    let txn = state.db.begin().await?;

    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;

    let existing = sponsors_repo::find_sponsor_by_id_for_update(&txn, sponsor_id)
        .await?
        .ok_or_else(|| AppError::NotFound("sponsor organization not found".to_string()))?;

    let mut active: sponsors::ActiveModel = existing.clone().into();
    let mut changed_fields: Vec<&'static str> = Vec::new();

    if let Some(name) = next_name {
        if !name.eq_ignore_ascii_case(existing.name.trim())
            && sponsors_repo::find_sponsor_by_name(&txn, &name)
                .await?
                .is_some()
        {
            return Err(AppError::Conflict(
                "sponsor organization name already exists".to_string(),
            ));
        }
        active.name = Set(name);
        changed_fields.push("name");
    }

    if let Some(logo) = next_logo {
        active.logo_url = Set(logo);
        changed_fields.push("logoUrl");
    }

    if let Some(desc) = next_description {
        active.description = Set(desc);
        changed_fields.push("description");
    }

    if let Some(website) = next_website {
        active.website_url = Set(website);
        changed_fields.push("websiteUrl");
    }

    active.updated_at = Set(now);
    active.updated_by = Set(Some(auth.user.id));

    let updated = sponsors_repo::update_sponsor(&txn, active)
        .await
        .map_err(|err| {
            if is_unique_violation(&err) {
                AppError::Conflict("sponsor organization name already exists".to_string())
            } else {
                AppError::Database(err)
            }
        })?;

    record_audit(
        &txn,
        Some(auth.user.id),
        "SPONSOR_UPDATED",
        "sponsors",
        Some(updated.id),
        None,
        json!({ "changedFields": changed_fields }),
    )
    .await?;

    txn.commit().await?;
    Ok(SponsorDto::from(updated))
}
