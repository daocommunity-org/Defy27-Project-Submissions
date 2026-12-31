//! Non-locking lookup for an active `admin_login_allowlist` row by case-insensitive email.

use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};

use crate::models::admin_login_allowlist;

/// Returns the active singleton `admin_login_allowlist` row matching `email` case-insensitively
/// **without** acquiring `FOR UPDATE` (safe when the caller already holds the shared
/// `lock_admin_allowlist_boundary` advisory lock).
pub async fn find_active_admin_allowlist_unlocked<C: ConnectionTrait>(
    db: &C,
    email: &str,
) -> Result<Option<admin_login_allowlist::Model>, DbErr> {
    let normalized = email.trim();
    admin_login_allowlist::Entity::find()
        .filter(Expr::cust_with_values(
            "lower(email) = lower($1)",
            [normalized],
        ))
        .filter(admin_login_allowlist::Column::RevokedAt.is_null())
        .one(db)
        .await
}
