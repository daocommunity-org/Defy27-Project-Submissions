//! Bulk-imports up to 1,000 `PARTICIPANT` emails into `allowlist`.

use std::collections::HashSet;

use chrono::Utc;
use sea_orm::{Set, TransactionTrait};
use serde_json::json;
use uuid::Uuid;
use validator::ValidateEmail;

use crate::dto::v1::admin::access::{
    ImportAccessRequest, ImportAccessResponse, ImportCounts, ImportOutcome, ImportRowResult,
};
use crate::errors::{AppError, AppResult, FieldError};
use crate::middleware::auth::AuthContext;
use crate::models::allowlist;
use crate::models::enums::PlatformRole;
use crate::repositories::auth as auth_repo;
use crate::services::common::audit::record_audit;
use crate::services::common::auth::reverify_actor_role;
use crate::state::AppState;
use crate::utils::db::is_unique_violation;

const MAX_EMAIL_CHARS: usize = 254;

/// Validates, deduplicates, and optionally inserts up to 1,000 `PARTICIPANT` emails.
pub async fn import_access(
    state: &AppState,
    auth: &AuthContext,
    req: ImportAccessRequest,
) -> AppResult<ImportAccessResponse> {
    if req.emails.is_empty() || req.emails.len() > 1000 {
        return Err(AppError::ValidationFailed {
            message: "Invalid import batch size".to_string(),
            fields: vec![FieldError {
                path: "emails".to_string(),
                code: "length".to_string(),
                message: "Provide between 1 and 1000 emails".to_string(),
            }],
        });
    }

    let now = Utc::now().fixed_offset();
    let txn = state.db.begin().await?;
    auth_repo::lock_admin_allowlist_boundary(&txn, false).await?;

    reverify_actor_role(&txn, auth, &[PlatformRole::Admin, PlatformRole::Oc]).await?;

    let mut seen: HashSet<String> = HashSet::with_capacity(req.emails.len());
    let mut counts = ImportCounts::default();
    let mut results = Vec::with_capacity(req.emails.len());

    for raw in req.emails {
        let trimmed = raw.trim();
        if trimmed.chars().count() > MAX_EMAIL_CHARS {
            let truncated: String = trimmed.chars().take(MAX_EMAIL_CHARS).collect();
            let email: String = truncated
                .to_lowercase()
                .chars()
                .take(MAX_EMAIL_CHARS)
                .collect();
            counts.invalid_email += 1;
            results.push(ImportRowResult {
                email,
                outcome: ImportOutcome::InvalidEmail,
            });
            continue;
        }

        let email = trimmed.to_lowercase();
        if email.chars().count() > MAX_EMAIL_CHARS || !email.validate_email() {
            counts.invalid_email += 1;
            results.push(ImportRowResult {
                email: email.chars().take(MAX_EMAIL_CHARS).collect(),
                outcome: ImportOutcome::InvalidEmail,
            });
            continue;
        }

        if !seen.insert(email.clone()) {
            counts.duplicate_input += 1;
            results.push(ImportRowResult {
                email,
                outcome: ImportOutcome::DuplicateInput,
            });
            continue;
        }

        if auth_repo::find_active_admin_allowlist_unlocked(&txn, &email)
            .await?
            .is_some()
        {
            counts.role_conflict += 1;
            results.push(ImportRowResult {
                email,
                outcome: ImportOutcome::RoleConflict,
            });
            continue;
        }

        if let Some(existing) = auth_repo::find_any_allowlist_by_email(&txn, &email).await? {
            let outcome = if existing.revoked_at.is_some() {
                counts.revoked_exists += 1;
                ImportOutcome::RevokedExists
            } else if existing.role == PlatformRole::Participant {
                counts.already_active += 1;
                ImportOutcome::AlreadyActive
            } else {
                counts.role_conflict += 1;
                ImportOutcome::RoleConflict
            };
            results.push(ImportRowResult { email, outcome });
            continue;
        }

        if !req.dry_run {
            // Use a SAVEPOINT so a racing unique violation (23505) never aborts the outer txn.
            let sp = txn.begin().await?;
            let insert_res = auth_repo::insert_allowlist(
                &sp,
                allowlist::ActiveModel {
                    id: Set(Uuid::new_v4()),
                    email: Set(email.clone()),
                    role: Set(PlatformRole::Participant),
                    sponsor_id: Set(None),
                    user_id: Set(None),
                    created_at: Set(now),
                    created_by: Set(auth.user.id),
                    updated_at: Set(now),
                    updated_by: Set(None),
                    revoked_at: Set(None),
                },
            )
            .await;

            match insert_res {
                Ok(_) => {
                    sp.commit().await?;
                    counts.created += 1;
                    results.push(ImportRowResult {
                        email,
                        outcome: ImportOutcome::Created,
                    });
                }
                Err(err) if is_unique_violation(&err) => {
                    sp.rollback().await?;
                    let outcome = match auth_repo::find_any_allowlist_by_email(&txn, &email).await?
                    {
                        Some(existing) if existing.revoked_at.is_some() => {
                            counts.revoked_exists += 1;
                            ImportOutcome::RevokedExists
                        }
                        Some(existing) if existing.role == PlatformRole::Participant => {
                            counts.already_active += 1;
                            ImportOutcome::AlreadyActive
                        }
                        _ => {
                            counts.role_conflict += 1;
                            ImportOutcome::RoleConflict
                        }
                    };
                    results.push(ImportRowResult { email, outcome });
                }
                Err(err) => {
                    let _ = sp.rollback().await;
                    return Err(AppError::Database(err));
                }
            }
        } else {
            counts.created += 1;
            results.push(ImportRowResult {
                email,
                outcome: ImportOutcome::Created,
            });
        }
    }

    if !req.dry_run {
        record_audit(
            &txn,
            Some(auth.user.id),
            "ALLOWLIST_BULK_IMPORTED",
            "allowlist",
            None,
            None,
            json!({
                "counts": counts,
                "totalRows": results.len(),
            }),
        )
        .await?;
    }

    txn.commit().await?;
    Ok(ImportAccessResponse {
        dry_run: req.dry_run,
        counts,
        results,
    })
}
