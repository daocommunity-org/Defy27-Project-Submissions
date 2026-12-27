//! Batch-fetches sponsor organizations for multiple sponsor IDs (zero N+1).

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, QueryFilter};
use uuid::Uuid;

use crate::models::sponsors;

/// Returns all sponsor organizations matching `sponsor_ids`.
pub async fn list_sponsors_by_ids<C: ConnectionTrait>(
    db: &C,
    sponsor_ids: &[Uuid],
) -> Result<Vec<sponsors::Model>, DbErr> {
    if sponsor_ids.is_empty() {
        return Ok(Vec::new());
    }
    sponsors::Entity::find()
        .filter(sponsors::Column::Id.is_in(sponsor_ids.iter().copied()))
        .all(db)
        .await
}
