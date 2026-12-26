//! Finds an `allowlist` row by case-insensitive email regardless of `revoked_at`.

use sea_orm::sea_query::Expr;
use sea_orm::{ConnectionTrait, DbErr, EntityTrait, QueryFilter};

use crate::models::allowlist;

/// Looks up any `allowlist` entry (active or revoked) matching `email` case-insensitively.
pub async fn find_any_allowlist_by_email<C: ConnectionTrait>(
    db: &C,
    email: &str,
) -> Result<Option<allowlist::Model>, DbErr> {
    let normalized = email.trim();
    allowlist::Entity::find()
        .filter(Expr::cust_with_values(
            "lower(email) = lower($1)",
            [normalized],
        ))
        .one(db)
        .await
}
