//! Finds an active `allowlist` entry by email with `FOR UPDATE` row locking.

use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter, QuerySelect};

use crate::models::allowlist;

/// Finds an active `allowlist` entry matching `email` case-insensitively under `FOR UPDATE`.
pub async fn find_active_allowlist<C: ConnectionTrait>(
    db: &C,
    email: &str,
) -> Result<Option<allowlist::Model>, DbErr> {
    allowlist::Entity::find()
        .filter(Expr::cust_with_values(
            "lower(email) = lower($1)",
            [email.trim().to_string()],
        ))
        .filter(allowlist::Column::RevokedAt.is_null())
        .lock_exclusive()
        .one(db)
        .await
}
