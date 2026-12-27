//! SeaORM entity for the `teams` table.

use sea_orm::entity::prelude::*;

/// Hackathon team record with unique name, join code, leader, and audit columns.
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "teams")]
pub struct Model {
    /// Team UUID primary key.
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    /// Unique trimmed display name (`1..=80` chars, case-insensitive uniqueness).
    pub name: String,
    /// Unique join code (`8..=32` chars, visible only to team leader and OC/ADMIN).
    pub join_code: String,
    /// Current team leader's user ID.
    pub leader_id: Uuid,
    /// Creation timestamp (UTC).
    pub created_at: DateTimeWithTimeZone,
    /// User who created the team.
    pub created_by: Uuid,
    /// Last update timestamp (UTC).
    pub updated_at: DateTimeWithTimeZone,
    /// User who last modified the team or its membership.
    pub updated_by: Option<Uuid>,
}

/// Entity relations for `teams`.
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
