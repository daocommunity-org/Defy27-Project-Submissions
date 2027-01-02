//! SeaORM entity for the `tracks` table.

use sea_orm::entity::prelude::*;

use super::enums::TrackKind;

/// Main or sponsor-backed hackathon track.
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "tracks")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub name: String,
    pub kind: TrackKind,
    pub sponsor_id: Option<Uuid>,
    pub description: Option<String>,
    pub qualification_requirements: Json,
    pub extra_points: Json,
    pub resources: Json,
    pub display_order: i32,
    pub created_at: DateTimeWithTimeZone,
    pub created_by: Uuid,
    pub updated_at: DateTimeWithTimeZone,
    pub updated_by: Option<Uuid>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
