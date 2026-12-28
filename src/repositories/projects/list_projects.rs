//! Paginated, filterable listing query for `projects`.

use sea_orm::sea_query::{Expr, NullOrdering};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, Order, PaginatorTrait, QueryFilter,
    QueryOrder,
};

use crate::models::projects;
use crate::repositories::projects::ProjectListFilter;
use crate::utils::db::escape_like_pattern;

/// Returns a page of projects matching `filter` plus the total matching row count.
///
/// Ordered deterministically by `submitted_at DESC NULLS LAST, updated_at DESC, id ASC`.
pub async fn list_projects<C: ConnectionTrait>(
    db: &C,
    filter: &ProjectListFilter,
) -> Result<(Vec<projects::Model>, u64), DbErr> {
    let mut query = projects::Entity::find();

    if let Some(status) = filter.status {
        query = query.filter(projects::Column::Status.eq(status));
    }

    if let Some(main_track_id) = filter.main_track_id {
        query = query.filter(projects::Column::MainTrackId.eq(main_track_id));
    }

    if let Some(sponsor_track_id) = filter.sponsor_track_id {
        query = query.filter(Expr::cust_with_values(
            "EXISTS (SELECT 1 FROM project_sponsor_applications psa WHERE psa.project_id = projects.id AND psa.track_id = $1)",
            [sponsor_track_id],
        ));
    }

    if let Some(awarded_track_id) = filter.awarded_track_id {
        query = query.filter(Expr::cust_with_values(
            "EXISTS (SELECT 1 FROM project_awards pa JOIN track_prizes tp ON tp.id = pa.prize_id WHERE pa.project_id = projects.id AND tp.track_id = $1)",
            [awarded_track_id],
        ));
    }

    if let Some((sponsor_id, applied)) = filter.applied_to_sponsor_id {
        let sql = if applied {
            "EXISTS (SELECT 1 FROM project_sponsor_applications psa JOIN tracks t ON t.id = psa.track_id WHERE psa.project_id = projects.id AND t.sponsor_id = $1)"
        } else {
            "NOT EXISTS (SELECT 1 FROM project_sponsor_applications psa JOIN tracks t ON t.id = psa.track_id WHERE psa.project_id = projects.id AND t.sponsor_id = $1)"
        };
        query = query.filter(Expr::cust_with_values(sql, [sponsor_id]));
    }

    if let Some(ref chain) = filter.chain {
        let trimmed = chain.trim();
        if !trimmed.is_empty() {
            query = query.filter(Expr::cust_with_values(
                "EXISTS (SELECT 1 FROM jsonb_array_elements_text(projects.chains) AS c WHERE lower(c) = lower($1))",
                [trimmed.to_string()],
            ));
        }
    }

    if let Some(has_awards) = filter.has_awards {
        let sql = if has_awards {
            "EXISTS (SELECT 1 FROM project_awards pa WHERE pa.project_id = projects.id)"
        } else {
            "NOT EXISTS (SELECT 1 FROM project_awards pa WHERE pa.project_id = projects.id)"
        };
        query = query.filter(Expr::cust(sql));
    }

    if let Some(ref q) = filter.q {
        let trimmed = q.trim();
        if !trimmed.is_empty() {
            let pattern = format!("%{}%", escape_like_pattern(trimmed));
            query = query.filter(Expr::cust_with_values(
                r"(COALESCE(projects.name, '') ILIKE $1 ESCAPE '\' OR COALESCE(projects.tagline, '') ILIKE $1 ESCAPE '\' OR projects.slug ILIKE $1 ESCAPE '\' OR EXISTS (SELECT 1 FROM teams tm WHERE tm.id = projects.team_id AND tm.name ILIKE $1 ESCAPE '\'))",
                [pattern],
            ));
        }
    }

    let total = query.clone().count(db).await?;
    let page_index = filter.page.saturating_sub(1);
    let items = query
        .order_by_with_nulls(
            projects::Column::SubmittedAt,
            Order::Desc,
            NullOrdering::Last,
        )
        .order_by_desc(projects::Column::UpdatedAt)
        .order_by(projects::Column::Id, Order::Asc)
        .paginate(db, filter.limit)
        .fetch_page(page_index)
        .await?;

    Ok((items, total))
}
