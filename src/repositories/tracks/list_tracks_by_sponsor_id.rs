//! Fetches all `SPONSOR` tracks belonging to a given sponsor organization.

use sea_orm::{ColumnTrait, ConnectionTrait, DbErr, EntityTrait, Order, QueryFilter, QueryOrder};
use uuid::Uuid;

use crate::models::enums::TrackKind;
use crate::models::tracks;

/// Returns all `SPONSOR` tracks owned by `sponsor_id` ordered by `(display_order, created_at, id)`.
pub async fn list_tracks_by_sponsor_id<C: ConnectionTrait>(
    db: &C,
    sponsor_id: Uuid,
) -> Result<Vec<tracks::Model>, DbErr> {
    tracks::Entity::find()
        .filter(tracks::Column::Kind.eq(TrackKind::Sponsor))
        .filter(tracks::Column::SponsorId.eq(sponsor_id))
        .order_by(tracks::Column::DisplayOrder, Order::Asc)
        .order_by(tracks::Column::CreatedAt, Order::Asc)
        .order_by(tracks::Column::Id, Order::Asc)
        .all(db)
        .await
}
