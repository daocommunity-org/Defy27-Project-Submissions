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
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::services::common::storage::delete_unreferenced_urls;
use crate::state::AppState;
use crate::utils::db::is_unique_violation;
use crate::utils::validation::{
    normalize_optional_http_url, validate_https_url, validate_nullable_custom_url,
};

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
        && req.x_url.is_none()
        && req.linkedin_url.is_none()
        && req.instagram_url.is_none()
        && req.github_url.is_none()
        && req.discord_url.is_none()
        && req.telegram_url.is_none()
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
        Some(opt) => Some(normalize_optional_http_url(opt, "logoUrl")?),
        None => None,
    };
    let next_website = match req.website_url {
        Some(opt) => Some(normalize_optional_http_url(opt, "websiteUrl")?),
        None => None,
    };
    let mut url_fields = Vec::new();
    let next_x =
        validate_nullable_custom_url(req.x_url, "xUrl", validate_https_url, &mut url_fields);
    let next_linkedin = validate_nullable_custom_url(
        req.linkedin_url,
        "linkedinUrl",
        validate_https_url,
        &mut url_fields,
    );
    let next_instagram = validate_nullable_custom_url(
        req.instagram_url,
        "instagramUrl",
        validate_https_url,
        &mut url_fields,
    );
    let next_github = validate_nullable_custom_url(
        req.github_url,
        "githubUrl",
        validate_https_url,
        &mut url_fields,
    );
    let next_discord = validate_nullable_custom_url(
        req.discord_url,
        "discordUrl",
        validate_https_url,
        &mut url_fields,
    );
    let next_telegram = validate_nullable_custom_url(
        req.telegram_url,
        "telegramUrl",
        validate_https_url,
        &mut url_fields,
    );
    if !url_fields.is_empty() {
        return Err(AppError::ValidationFailed {
            message: "Invalid social URL".to_string(),
            fields: url_fields,
        });
    }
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

    let old_logo_url = existing.logo_url.clone();
    let mut active: sponsors::ActiveModel = existing.clone().into();
    let mut changed_fields: Vec<&'static str> = Vec::new();

    if let Some(name) = next_name {
        if sponsors_repo::find_sponsor_by_name(&txn, &name)
            .await?
            .is_some_and(|found| found.id != existing.id)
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

    if let Some(x_url) = next_x {
        active.x_url = Set(x_url);
        changed_fields.push("xUrl");
    }

    if let Some(linkedin_url) = next_linkedin {
        active.linkedin_url = Set(linkedin_url);
        changed_fields.push("linkedinUrl");
    }

    if let Some(instagram_url) = next_instagram {
        active.instagram_url = Set(instagram_url);
        changed_fields.push("instagramUrl");
    }

    if let Some(github_url) = next_github {
        active.github_url = Set(github_url);
        changed_fields.push("githubUrl");
    }

    if let Some(discord_url) = next_discord {
        active.discord_url = Set(discord_url);
        changed_fields.push("discordUrl");
    }

    if let Some(telegram_url) = next_telegram {
        active.telegram_url = Set(telegram_url);
        changed_fields.push("telegramUrl");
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

    if let Some(old_url) = old_logo_url {
        delete_unreferenced_urls(state, vec![old_url], &[updated.logo_url.as_deref()]).await;
    }

    Ok(SponsorDto::from(updated))
}
