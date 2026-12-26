//! Offline singleton root `ADMIN` bootstrap and rotation service.

use chrono::Utc;
use sea_orm::{DatabaseConnection, Set, TransactionTrait};
use serde_json::json;
use validator::ValidateEmail;

use crate::errors::{AppError, AppResult, FieldError};
use crate::models::admin_login_allowlist;
use crate::repositories::auth as auth_repo;
use crate::services::audit::record_audit;

/// Options for [`bootstrap_admin`].
#[derive(Debug, Clone)]
pub struct BootstrapAdminOptions {
    /// Approved root `ADMIN` email address.
    pub email: String,
    /// When `true`, allows replacing an existing singleton admin email and revokes all active admin sessions.
    pub rotate: bool,
    /// Mandatory reason when `rotate == true`.
    pub reason: Option<String>,
}

/// Outcome returned by [`bootstrap_admin`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootstrapAdminOutcome {
    /// Singleton row was created for the first time.
    Created(String),
    /// Singleton row was already active with the same email (idempotent no-op).
    AlreadyConfigured(String),
    /// Singleton row was rotated to a new email and active admin sessions were revoked.
    Rotated {
        /// Previously configured email address.
        old_email: String,
        /// Newly configured email address.
        new_email: String,
        /// Number of active admin sessions revoked.
        revoked_sessions: u64,
    },
}

/// Seeds or rotates the singleton `admin_login_allowlist` row inside a single DB transaction.
///
/// Rejects emails that already exist as active rows in `allowlist` (dual-role protection).
pub async fn bootstrap_admin(
    db: &DatabaseConnection,
    opts: BootstrapAdminOptions,
) -> AppResult<BootstrapAdminOutcome> {
    let email = opts.email.trim().to_lowercase();
    if !email.validate_email() {
        return Err(AppError::ValidationFailed {
            message: "Invalid admin email address".to_string(),
            fields: vec![FieldError {
                path: "email".to_string(),
                code: "email".to_string(),
                message: "Must be a valid email address".to_string(),
            }],
        });
    }

    let trimmed_reason = opts
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    if opts.rotate && trimmed_reason.is_none() {
        return Err(AppError::ValidationFailed {
            message: "Rotation reason is required".to_string(),
            fields: vec![FieldError {
                path: "reason".to_string(),
                code: "required".to_string(),
                message: "Provide a non-empty --reason when using --rotate".to_string(),
            }],
        });
    }

    let now = Utc::now().fixed_offset();
    let txn = db.begin().await?;
    auth_repo::lock_admin_allowlist_boundary(&txn, true).await?;

    let existing = auth_repo::find_admin_singleton_for_update(&txn).await?;

    // Reject dual-role configuration against active event allowlist rows.
    if auth_repo::find_active_allowlist(&txn, &email)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(
            "email already holds an active non-ADMIN allowlist role".to_string(),
        ));
    }

    let outcome = match existing {
        None => {
            auth_repo::insert_admin_allowlist(
                &txn,
                admin_login_allowlist::ActiveModel {
                    singleton: Set(true),
                    email: Set(email.clone()),
                    user_id: Set(None),
                    created_at: Set(now),
                    created_by: Set(None),
                    updated_at: Set(now),
                    updated_by: Set(None),
                    revoked_at: Set(None),
                },
            )
            .await?;

            record_audit(
                &txn,
                None,
                "ADMIN_BOOTSTRAPPED",
                "admin_login_allowlist",
                None,
                trimmed_reason,
                json!({ "email": email }),
            )
            .await?;

            BootstrapAdminOutcome::Created(email)
        }
        Some(row)
            if !opts.rotate
                && row.email.trim().eq_ignore_ascii_case(&email)
                && row.revoked_at.is_none() =>
        {
            BootstrapAdminOutcome::AlreadyConfigured(row.email)
        }
        Some(_) if !opts.rotate => {
            return Err(AppError::Conflict(
                "singleton admin is already configured; pass --rotate --reason <text> to replace it"
                    .to_string(),
            ));
        }
        Some(row) => {
            let old_email = row.email.clone();
            let mut active: admin_login_allowlist::ActiveModel = row.into();
            active.email = Set(email.clone());
            active.user_id = Set(None);
            active.revoked_at = Set(None);
            active.updated_at = Set(now);
            active.updated_by = Set(None);
            auth_repo::update_admin_allowlist(&txn, active).await?;

            let revoked_sessions = auth_repo::revoke_all_admin_sessions(&txn, now).await?;

            record_audit(
                &txn,
                None,
                "ADMIN_ROTATED",
                "admin_login_allowlist",
                None,
                trimmed_reason,
                json!({
                    "oldEmail": old_email,
                    "newEmail": email,
                    "revokedSessions": revoked_sessions,
                }),
            )
            .await?;

            BootstrapAdminOutcome::Rotated {
                old_email,
                new_email: email,
                revoked_sessions,
            }
        }
    };

    txn.commit().await?;
    Ok(outcome)
}
