//! Fetches a track by trimmed case-insensitive name.

use sea_orm::sea_query::Expr;
use sea_orm::{ConnectionTrait, DbErr, EntityTrait, QueryFilter};

use crate::models::tracks;

/// Looks up a track matching `lower(trim(name)) = lower(trim($1))`.
pub async fn find_track_by_name<C: ConnectionTrait>(
    db: &C,
    name: &str,
) -> Result<Option<tracks::Model>, DbErr> {
    let trimmed = name.trim();
    tracks::Entity::find()
        .filter(Expr::cust_with_values(
            "lower(trim(name)) = lower(trim($1))",
            [trimmed],
        ))
        .one(db)
        .await
}
