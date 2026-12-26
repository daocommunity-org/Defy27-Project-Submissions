//! Helper for recording append-only `audit_logs` entries inside a DB transaction.

use chrono::Utc;
use sea_orm::{ConnectionTrait, Set};
use serde_json::Value;
use uuid::Uuid;

use crate::errors::AppResult;
use crate::models::audit_logs;
use crate::repositories::audit as audit_repo;

/// Writes a single redacted `audit_logs` row using the caller's transaction/connection.
pub async fn record_audit<C: ConnectionTrait>(
    txn: &C,
    actor_id: Option<Uuid>,
    action: &str,
    target_type: &str,
    target_id: Option<Uuid>,
    reason: Option<String>,
    metadata: Value,
) -> AppResult<()> {
    let now = Utc::now().fixed_offset();
    audit_repo::insert_audit_log(
        txn,
        audit_logs::ActiveModel {
            actor_id: Set(actor_id),
            action: Set(action.to_string()),
            target_type: Set(target_type.to_string()),
            target_id: Set(target_id),
            reason: Set(reason),
            metadata: Set(metadata),
            created_at: Set(now),
            ..Default::default()
        },
    )
    .await?;
    Ok(())
}
