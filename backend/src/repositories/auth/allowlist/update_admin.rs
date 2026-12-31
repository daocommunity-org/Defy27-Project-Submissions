//! Updates the singleton `admin_login_allowlist` row.

use sea_orm::{ActiveModelTrait, ConnectionTrait, DbErr};

use crate::models::admin_login_allowlist;

/// Persists changes to the singleton `admin_login_allowlist` row within the caller's connection or transaction.
pub async fn update_admin_allowlist<C: ConnectionTrait>(
    db: &C,
    model: admin_login_allowlist::ActiveModel,
) -> Result<admin_login_allowlist::Model, DbErr> {
    model.update(db).await
}
