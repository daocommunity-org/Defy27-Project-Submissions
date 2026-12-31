//! Looks up a sponsor organization by case-insensitive trimmed name.

use sea_orm::sea_query::Expr;
use sea_orm::{ConnectionTrait, DbErr, EntityTrait, QueryFilter};

use crate::models::sponsors;

/// Returns the sponsor organization whose trimmed name matches `name` case-insensitively.
pub async fn find_sponsor_by_name<C: ConnectionTrait>(
    db: &C,
    name: &str,
) -> Result<Option<sponsors::Model>, DbErr> {
    let trimmed = name.trim();
    sponsors::Entity::find()
        .filter(Expr::cust_with_values(
            "lower(trim(name)) = lower(trim($1))",
            [trimmed],
        ))
        .one(db)
        .await
}
