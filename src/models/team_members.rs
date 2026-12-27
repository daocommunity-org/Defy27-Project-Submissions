//! SeaORM entity for the `team_members` table.

use sea_orm::entity::prelude::*;

/// Team membership linking a participant (`user_id`, globally unique) to a team (`team_id`).
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "team_members")]
pub struct Model {
    /// Team UUID (composite PK part 1).
    #[sea_orm(primary_key, auto_increment = false)]
    pub team_id: Uuid,
    /// Member user UUID (composite PK part 2; also globally UNIQUE).
    #[sea_orm(primary_key, auto_increment = false)]
    pub user_id: Uuid,
    /// Timestamp when the user joined the team (UTC).
    pub joined_at: DateTimeWithTimeZone,
    /// Creation timestamp (UTC).
    pub created_at: DateTimeWithTimeZone,
    /// User who created the membership record.
    pub created_by: Uuid,
    /// Last update timestamp (UTC).
    pub updated_at: DateTimeWithTimeZone,
    /// User who last modified the membership record.
    pub updated_by: Option<Uuid>,
}

/// Entity relations for `team_members`.
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
