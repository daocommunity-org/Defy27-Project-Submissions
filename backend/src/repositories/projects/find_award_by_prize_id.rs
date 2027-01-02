//! Looks up an existing award row for a given `prize_id`.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::project_awards;

/// Returns the existing `project_awards` row for `prize_id`, if already assigned.
pub async fn find_project_award_by_prize_id<C: ConnectionTrait>(
    db: &C,
    prize_id: Uuid,
) -> Result<Option<project_awards::Model>, DbErr> {
    project_awards::Entity::find()
        .filter(project_awards::Column::PrizeId.eq(prize_id))
        .one(db)
        .await
}
