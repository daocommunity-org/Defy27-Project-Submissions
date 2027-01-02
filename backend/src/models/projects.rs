//! SeaORM entity for the `projects` table.

use sea_orm::entity::prelude::*;

use super::enums::ProjectStatus;

/// Hackathon project belonging to a single team (supports multi-step draft saving and submission).
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "projects")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub team_id: Uuid,
    pub slug: String,
    pub status: ProjectStatus,
    pub revision: i32,
    pub name: Option<String>,
    pub tagline: Option<String>,
    pub description: Option<String>,
    pub how_its_made: Option<String>,
    pub main_track_id: Option<Uuid>,
    pub source_code_url: Option<String>,
    pub live_demo_url: Option<String>,
    pub pitch_deck_url: Option<String>,
    pub logo_url: Option<String>,
    pub cover_image_url: Option<String>,
    pub gallery_images: Json,
    pub demo_video_url: Option<String>,
    pub tech_stack: Json,
    pub chains: Json,
    pub deployments: Json,
    pub submitted_at: Option<DateTimeWithTimeZone>,
    pub submitted_snapshot: Option<Json>,
    pub disqualified_at: Option<DateTimeWithTimeZone>,
    pub disqualification_reason: Option<String>,
    pub created_at: DateTimeWithTimeZone,
    pub created_by: Uuid,
    pub updated_at: DateTimeWithTimeZone,
    pub updated_by: Option<Uuid>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
