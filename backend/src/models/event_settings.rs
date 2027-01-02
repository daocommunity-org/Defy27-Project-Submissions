//! SeaORM entity for the singleton `event_settings` table.

use sea_orm::entity::prelude::*;

/// Singleton hackathon configuration, time windows, and team-size rules.
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "event_settings")]
pub struct Model {
    /// Singleton primary key (always `true`, enforced by DB `CHECK`).
    #[sea_orm(primary_key, auto_increment = false)]
    pub singleton: bool,
    /// Display name of the event.
    pub name: String,
    /// Event display timezone identifier (e.g. `Asia/Kolkata`).
    pub timezone: String,
    /// Current rules document version label.
    pub rules_version: String,
    /// Event rules in Markdown format.
    pub rules_markdown: String,
    /// Timestamp when participant team and submission actions open.
    pub start_at: DateTimeWithTimeZone,
    /// Hard deadline when participant team and submission actions lock.
    pub end_at: DateTimeWithTimeZone,
    /// Mandatory timestamp when the public project showcase opens (`>= end_at`).
    pub showcase_release_at: DateTimeWithTimeZone,
    /// Minimum allowed team size (defaults to `4`).
    pub min_team_size: i32,
    /// Maximum allowed team size (defaults to `6`, capped at `20`).
    pub max_team_size: i32,
    /// Manual switch controlling whether team and submission writes are allowed.
    pub submissions_open: bool,
    /// Manual switch controlling whether the public project showcase is accessible.
    pub showcase_open: bool,
    /// Creation timestamp (UTC).
    pub created_at: DateTimeWithTimeZone,
    /// User who created the singleton settings row (nullable for system/CLI inserts).
    pub created_by: Option<Uuid>,
    /// Last update timestamp (UTC).
    pub updated_at: DateTimeWithTimeZone,
    /// User who last modified the singleton settings row.
    pub updated_by: Option<Uuid>,
}

/// Entity relations for `event_settings`.
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
