//! Fetches a track prize by track UUID and trimmed case-insensitive `prize_name`.

use sea_orm::sea_query::Expr;
use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::track_prizes;

/// Looks up a prize within `track_id` matching `lower(trim(prize_name)) = lower(trim($2))`.
pub async fn find_prize_by_track_and_name<C: ConnectionTrait>(
    db: &C,
    track_id: Uuid,
    prize_name: &str,
) -> Result<Option<track_prizes::Model>, DbErr> {
    let trimmed = prize_name.trim();
    track_prizes::Entity::find()
        .filter(track_prizes::Column::TrackId.eq(track_id))
        .filter(Expr::cust_with_values(
            "lower(trim(prize_name)) = lower(trim($1))",
            [trimmed],
        ))
        .one(db)
        .await
}
