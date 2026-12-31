//! Finds an active `admin_login_allowlist` entry by email with `FOR UPDATE` row locking.

use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QuerySelect};

use crate::models::admin_login_allowlist;

/// Finds an active singleton `admin_login_allowlist` entry matching `email` case-insensitively under `FOR UPDATE`.
pub async fn find_active_admin_allowlist<C: ConnectionTrait>(
    db: &C,
    email: &str,
) -> Result<Option<admin_login_allowlist::Model>, DbErr> {
    admin_login_allowlist::Entity::find_by_id(true)
        .filter(Expr::cust_with_values(
            "lower(email) = lower($1)",
            [email.trim().to_string()],
        ))
        .filter(admin_login_allowlist::Column::RevokedAt.is_null())
        .lock_exclusive()
        .one(db)
        .await
}
