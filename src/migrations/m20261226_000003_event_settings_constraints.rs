//! Migration tightening `event_settings` constraints: mandatory `showcase_release_at >= end_at`,
//! team-size defaults (`min = 4`, `max = 6`, capped at `20`), and string length checks.

use sea_orm_migration::prelude::*;

/// Migration executing `sql/0003_event_settings_constraints.up.sql` and `.down.sql`.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0003_event_settings_constraints.up.sql"))
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0003_event_settings_constraints.down.sql"))
            .await?;

        Ok(())
    }
}
