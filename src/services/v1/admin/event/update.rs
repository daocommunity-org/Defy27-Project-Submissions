//! Creates or partially updates singleton `event_settings` (root `ADMIN` only).

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;

use crate::dto::v1::admin::event::{AdminEventSettingsDto, UpdateEventSettingsRequest};
use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::models::enums::PlatformRole;
use crate::models::event_settings;
use crate::repositories::event as event_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::state::AppState;

const DEFAULT_EVENT_NAME: &str = "Defy '27";
const DEFAULT_TIMEZONE: &str = "Asia/Kolkata";
const DEFAULT_RULES_VERSION: &str = "1.0";
const DEFAULT_RULES_MARKDOWN: &str = "";
const DEFAULT_MIN_TEAM_SIZE: i32 = 4;
const DEFAULT_MAX_TEAM_SIZE: i32 = 6;
const MAX_TEAM_SIZE_CAP: i32 = 20;

fn validate_trimmed_required(
    value: Option<String>,
    field_path: &'static str,
    max_chars: usize,
    fields: &mut Vec<FieldError>,
) -> Option<String> {
    match value {
        Some(raw) => {
            let trimmed = raw.trim().to_string();
            let char_len = trimmed.chars().count();
            if char_len == 0 || char_len > max_chars {
                fields.push(FieldError {
                    path: field_path.to_string(),
                    code: "length".to_string(),
                    message: format!("Must be between 1 and {max_chars} characters"),
                });
                None
            } else {
                Some(trimmed)
            }
        }
        None => None,
    }
}

/// Upserts or partially updates singleton `event_settings`, enforces chronological and
/// team-size invariants, maintains audit columns, and records `EVENT_SETTINGS_CREATED`
/// or `EVENT_SETTINGS_UPDATED`.
pub async fn update_event_settings(
    state: &AppState,
    auth: &AuthContext,
    req: UpdateEventSettingsRequest,
) -> AppResult<AdminEventSettingsDto> {
    if req.name.is_none()
        && req.timezone.is_none()
        && req.rules_version.is_none()
        && req.rules_markdown.is_none()
        && req.start_at.is_none()
        && req.end_at.is_none()
        && req.showcase_release_at.is_none()
        && req.min_team_size.is_none()
        && req.max_team_size.is_none()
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

    let mut fields = Vec::new();
    let next_name = validate_trimmed_required(req.name, "name", 120, &mut fields);
    let next_timezone = validate_trimmed_required(req.timezone, "timezone", 64, &mut fields);
    let next_rules_version =
        validate_trimmed_required(req.rules_version, "rulesVersion", 40, &mut fields);

    let next_rules_markdown = match req.rules_markdown {
        Some(raw) => {
            if raw.chars().count() > 50_000 {
                fields.push(FieldError {
                    path: "rulesMarkdown".to_string(),
                    code: "length".to_string(),
                    message: "Must be at most 50000 characters".to_string(),
                });
                None
            } else {
                Some(raw)
            }
        }
        None => None,
    };

    if !fields.is_empty() {
        return Err(AppError::ValidationFailed {
            message: "Request validation failed".to_string(),
            fields,
        });
    }

    let now = Utc::now().fixed_offset();
    let txn = state.db.begin().await?;
    event_repo::lock_event_settings(&txn).await?;

    reverify_actor_role(&txn, auth, &[PlatformRole::Admin]).await?;

    let existing = event_repo::find_event_settings_for_update(&txn).await?;

    let saved = if let Some(existing) = existing {
        let target_start = req.start_at.unwrap_or(existing.start_at);
        let target_end = req.end_at.unwrap_or(existing.end_at);
        let target_showcase = req
            .showcase_release_at
            .unwrap_or(existing.showcase_release_at);
        let target_min = req.min_team_size.unwrap_or(existing.min_team_size);
        let target_max = req.max_team_size.unwrap_or(existing.max_team_size);

        validate_invariants(
            target_start,
            target_end,
            target_showcase,
            target_min,
            target_max,
            &mut fields,
        );
        if !fields.is_empty() {
            return Err(AppError::ValidationFailed {
                message: "Event settings validation failed".to_string(),
                fields,
            });
        }

        let mut active: event_settings::ActiveModel = existing.into();
        let mut changed_fields: Vec<&'static str> = Vec::new();

        if let Some(name) = next_name {
            active.name = Set(name);
            changed_fields.push("name");
        }
        if let Some(timezone) = next_timezone {
            active.timezone = Set(timezone);
            changed_fields.push("timezone");
        }
        if let Some(rules_version) = next_rules_version {
            active.rules_version = Set(rules_version);
            changed_fields.push("rulesVersion");
        }
        if let Some(rules_markdown) = next_rules_markdown {
            active.rules_markdown = Set(rules_markdown);
            changed_fields.push("rulesMarkdown");
        }
        if let Some(start_at) = req.start_at {
            active.start_at = Set(start_at);
            changed_fields.push("startAt");
        }
        if let Some(end_at) = req.end_at {
            active.end_at = Set(end_at);
            changed_fields.push("endAt");
        }
        if let Some(showcase_release_at) = req.showcase_release_at {
            active.showcase_release_at = Set(showcase_release_at);
            changed_fields.push("showcaseReleaseAt");
        }
        if let Some(min_team_size) = req.min_team_size {
            active.min_team_size = Set(min_team_size);
            changed_fields.push("minTeamSize");
        }
        if let Some(max_team_size) = req.max_team_size {
            active.max_team_size = Set(max_team_size);
            changed_fields.push("maxTeamSize");
        }

        active.updated_at = Set(now);
        active.updated_by = Set(Some(auth.user.id));

        let updated = event_repo::update_event_settings(&txn, active).await?;
        record_audit(
            &txn,
            Some(auth.user.id),
            "EVENT_SETTINGS_UPDATED",
            "event_settings",
            None,
            None,
            json!({ "changedFields": changed_fields }),
        )
        .await?;
        updated
    } else {
        if req.start_at.is_none() {
            fields.push(FieldError {
                path: "startAt".to_string(),
                code: "required".to_string(),
                message: "Required when initializing event settings".to_string(),
            });
        }
        if req.end_at.is_none() {
            fields.push(FieldError {
                path: "endAt".to_string(),
                code: "required".to_string(),
                message: "Required when initializing event settings".to_string(),
            });
        }
        if req.showcase_release_at.is_none() {
            fields.push(FieldError {
                path: "showcaseReleaseAt".to_string(),
                code: "required".to_string(),
                message: "Required when initializing event settings".to_string(),
            });
        }
        if !fields.is_empty() {
            return Err(AppError::ValidationFailed {
                message: "Missing required fields for initial event settings".to_string(),
                fields,
            });
        }

        let start_at = req.start_at.expect("validated present");
        let end_at = req.end_at.expect("validated present");
        let showcase_release_at = req.showcase_release_at.expect("validated present");
        let min_team_size = req.min_team_size.unwrap_or(DEFAULT_MIN_TEAM_SIZE);
        let max_team_size = req.max_team_size.unwrap_or(DEFAULT_MAX_TEAM_SIZE);

        validate_invariants(
            start_at,
            end_at,
            showcase_release_at,
            min_team_size,
            max_team_size,
            &mut fields,
        );
        if !fields.is_empty() {
            return Err(AppError::ValidationFailed {
                message: "Event settings validation failed".to_string(),
                fields,
            });
        }

        let name = next_name.unwrap_or_else(|| DEFAULT_EVENT_NAME.to_string());
        let timezone = next_timezone.unwrap_or_else(|| DEFAULT_TIMEZONE.to_string());
        let rules_version = next_rules_version.unwrap_or_else(|| DEFAULT_RULES_VERSION.to_string());
        let rules_markdown =
            next_rules_markdown.unwrap_or_else(|| DEFAULT_RULES_MARKDOWN.to_string());

        let created = event_repo::insert_event_settings(
            &txn,
            event_settings::ActiveModel {
                singleton: Set(true),
                name: Set(name),
                timezone: Set(timezone),
                rules_version: Set(rules_version),
                rules_markdown: Set(rules_markdown),
                start_at: Set(start_at),
                end_at: Set(end_at),
                showcase_release_at: Set(showcase_release_at),
                min_team_size: Set(min_team_size),
                max_team_size: Set(max_team_size),
                created_at: Set(now),
                created_by: Set(Some(auth.user.id)),
                updated_at: Set(now),
                updated_by: Set(Some(auth.user.id)),
            },
        )
        .await?;

        record_audit(
            &txn,
            Some(auth.user.id),
            "EVENT_SETTINGS_CREATED",
            "event_settings",
            None,
            None,
            json!({
                "startAt": created.start_at,
                "endAt": created.end_at,
                "showcaseReleaseAt": created.showcase_release_at,
                "minTeamSize": created.min_team_size,
                "maxTeamSize": created.max_team_size,
            }),
        )
        .await?;
        created
    };

    txn.commit().await?;
    Ok(AdminEventSettingsDto::from_model(saved, now))
}

fn validate_invariants(
    start_at: chrono::DateTime<chrono::FixedOffset>,
    end_at: chrono::DateTime<chrono::FixedOffset>,
    showcase_release_at: chrono::DateTime<chrono::FixedOffset>,
    min_team_size: i32,
    max_team_size: i32,
    fields: &mut Vec<FieldError>,
) {
    if start_at >= end_at {
        fields.push(FieldError {
            path: "endAt".to_string(),
            code: "range".to_string(),
            message: "Must be strictly after startAt".to_string(),
        });
    }
    if showcase_release_at < end_at {
        fields.push(FieldError {
            path: "showcaseReleaseAt".to_string(),
            code: "range".to_string(),
            message: "Must be on or after endAt".to_string(),
        });
    }
    if !(1..=MAX_TEAM_SIZE_CAP).contains(&min_team_size) {
        fields.push(FieldError {
            path: "minTeamSize".to_string(),
            code: "range".to_string(),
            message: "Must be between 1 and 20".to_string(),
        });
    }
    if !(1..=MAX_TEAM_SIZE_CAP).contains(&max_team_size) {
        fields.push(FieldError {
            path: "maxTeamSize".to_string(),
            code: "range".to_string(),
            message: "Must be between 1 and 20".to_string(),
        });
    }
    if min_team_size > max_team_size {
        fields.push(FieldError {
            path: "maxTeamSize".to_string(),
            code: "range".to_string(),
            message: "Must be greater than or equal to minTeamSize".to_string(),
        });
    }
}
