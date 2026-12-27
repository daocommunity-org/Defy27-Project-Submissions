//! Looks up a participant's current team membership by user ID.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::team_members;

/// Finds the active membership row for `user_id`, if any.
pub async fn find_member_by_user_id<C: ConnectionTrait>(
    db: &C,
    user_id: Uuid,
) -> Result<Option<team_members::Model>, DbErr> {
    team_members::Entity::find()
        .filter(team_members::Column::UserId.eq(user_id))
        .one(db)
        .await
}
