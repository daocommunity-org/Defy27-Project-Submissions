//! Inserts an append-only row into `audit_logs`.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::audit_logs;

/// Inserts a new `audit_logs` record within the caller's connection or transaction.
pub async fn insert_audit_log<C: ConnectionTrait>(
    db: &C,
    model: audit_logs::ActiveModel,
) -> Result<audit_logs::Model, DbErr> {
    model.insert(db).await
}
