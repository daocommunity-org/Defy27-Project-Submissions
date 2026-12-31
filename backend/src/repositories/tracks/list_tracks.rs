//! Paginated, filterable public track listing query.

use sea_orm::sea_query::Expr;
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, Order, PaginatorTrait, QueryFilter,
    QueryOrder,
};

use crate::models::tracks;
use crate::repositories::tracks::TrackListFilter;
use crate::utils::db::escape_like_pattern;

/// Returns a page of tracks ordered by `(display_order, created_at, id)` plus total count.
pub async fn list_tracks<C: ConnectionTrait>(
    db: &C,
    filter: &TrackListFilter,
) -> Result<(Vec<tracks::Model>, u64), DbErr> {
    let mut query = tracks::Entity::find();

    if let Some(kind) = filter.kind {
        query = query.filter(tracks::Column::Kind.eq(kind));
    }

    if let Some(sponsor_id) = filter.sponsor_id {
        query = query.filter(tracks::Column::SponsorId.eq(sponsor_id));
    }

    if let Some(ref q) = filter.q {
        let trimmed = q.trim();
        if !trimmed.is_empty() {
            let pattern = format!("%{}%", escape_like_pattern(trimmed));
            query = query.filter(Expr::cust_with_values(
                r"(tracks.name ILIKE $1 ESCAPE '\' OR COALESCE(tracks.description, '') ILIKE $1 ESCAPE '\' OR EXISTS (SELECT 1 FROM sponsors s WHERE s.id = tracks.sponsor_id AND s.name ILIKE $1 ESCAPE '\') OR EXISTS (SELECT 1 FROM track_prizes tp WHERE tp.track_id = tracks.id AND (tp.prize_name ILIKE $1 ESCAPE '\' OR tp.prize ILIKE $1 ESCAPE '\')))",
                [pattern],
            ));
        }
    }

    let total = query.clone().count(db).await?;
    let page_index = filter.page.saturating_sub(1);
    let items = query
        .order_by(tracks::Column::DisplayOrder, Order::Asc)
        .order_by(tracks::Column::CreatedAt, Order::Asc)
        .order_by(tracks::Column::Id, Order::Asc)
        .paginate(db, filter.limit)
        .fetch_page(page_index)
        .await?;

    Ok((items, total))
}
