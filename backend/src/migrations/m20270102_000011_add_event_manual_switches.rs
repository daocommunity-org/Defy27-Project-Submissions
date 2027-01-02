//! Migration adding manual `submissions_open` and `showcase_open` switches to `event_settings`.

use sea_orm_migration::prelude::*;

/// Migration executing `sql/0011_event_manual_switches.up.sql` and `.down.sql`.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0011_event_manual_switches.up.sql"))
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0011_event_manual_switches.down.sql"))
            .await?;

        Ok(())
    }
}
