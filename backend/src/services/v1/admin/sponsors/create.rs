//! Creates a new simplified sponsor organization (`ADMIN` only).

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;

use crate::dto::v1::admin::sponsors::{CreateSponsorRequest, SponsorDto};
use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::models::sponsors;
use crate::repositories::sponsors as sponsors_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::state::AppState;
use crate::utils::db::is_unique_violation;
use crate::utils::validation::{
    normalize_optional_http_url, validate_https_url, validate_nullable_custom_url,
};

/// Creates a sponsor organization with audit columns and writes a `SPONSOR_CREATED` audit log.
pub async fn create_sponsor(
    state: &AppState,
    auth: &AuthContext,
    req: CreateSponsorRequest,
) -> AppResult<SponsorDto> {
    let name = req.name.trim().to_string();
    if name.is_empty() || name.chars().count() > 120 {
        return Err(AppError::ValidationFailed {
            message: "Invalid sponsor name".to_string(),
            fields: vec![FieldError {
                path: "name".to_string(),
                code: "length".to_string(),
                message: "Must be between 1 and 120 characters".to_string(),
            }],
        });
    }

    let logo_url = normalize_optional_http_url(req.logo_url, "logoUrl")?;
    let website_url = normalize_optional_http_url(req.website_url, "websiteUrl")?;
    let mut url_fields = Vec::new();
    let x_url = validate_nullable_custom_url(
        req.x_url.map(Some),
        "xUrl",
        validate_https_url,
        &mut url_fields,
    )
    .flatten();
    let linkedin_url = validate_nullable_custom_url(
        req.linkedin_url.map(Some),
        "linkedinUrl",
        validate_https_url,
        &mut url_fields,
    )
    .flatten();
    let instagram_url = validate_nullable_custom_url(
        req.instagram_url.map(Some),
        "instagramUrl",
        validate_https_url,
        &mut url_fields,
    )
    .flatten();
    let github_url = validate_nullable_custom_url(
        req.github_url.map(Some),
        "githubUrl",
        validate_https_url,
        &mut url_fields,
    )
    .flatten();
    let discord_url = validate_nullable_custom_url(
        req.discord_url.map(Some),
        "discordUrl",
        validate_https_url,
        &mut url_fields,
    )
    .flatten();
    let telegram_url = validate_nullable_custom_url(
        req.telegram_url.map(Some),
        "telegramUrl",
        validate_https_url,
        &mut url_fields,
    )
    .flatten();
    if !url_fields.is_empty() {
        return Err(AppError::ValidationFailed {
            message: "Invalid social URL".to_string(),
            fields: url_fields,
        });
    }
    let description = req
        .description
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty());

    let now = Utc::now().fixed_offset();
    let txn = state.db.begin().await?;

    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;

    if sponsors_repo::find_sponsor_by_name(&txn, &name)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(
            "sponsor organization name already exists".to_string(),
        ));
    }

    let model = sponsors_repo::insert_sponsor(
        &txn,
        sponsors::ActiveModel {
            id: Set(Uuid::new_v4()),
            name: Set(name.clone()),
            logo_url: Set(logo_url),
            description: Set(description),
            website_url: Set(website_url),
            x_url: Set(x_url),
            linkedin_url: Set(linkedin_url),
            instagram_url: Set(instagram_url),
            github_url: Set(github_url),
            discord_url: Set(discord_url),
            telegram_url: Set(telegram_url),
            created_at: Set(now),
            created_by: Set(auth.user.id),
            updated_at: Set(now),
            updated_by: Set(None),
        },
    )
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
        "SPONSOR_CREATED",
        "sponsors",
        Some(model.id),
        None,
        json!({ "name": model.name }),
    )
    .await?;

    txn.commit().await?;
    Ok(SponsorDto::from(model))
}
