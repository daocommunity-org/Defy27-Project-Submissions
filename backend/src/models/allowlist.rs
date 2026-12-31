//! SeaORM entity for the `allowlist` table.

use sea_orm::entity::prelude::*;

use super::enums::PlatformRole;

/// Single-event email allowlist entry for `PARTICIPANT`, `SPONSOR`, and `OC`.
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "allowlist")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub email: String,
    pub role: PlatformRole,
    pub sponsor_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub created_at: DateTimeWithTimeZone,
    pub created_by: Uuid,
    pub updated_at: DateTimeWithTimeZone,
    pub updated_by: Option<Uuid>,
    pub revoked_at: Option<DateTimeWithTimeZone>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
