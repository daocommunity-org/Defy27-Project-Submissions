//! Migration creating `teams` and `team_members` tables with uniqueness and audit columns.

use sea_orm_migration::prelude::*;

/// Migration executing `sql/0004_teams_tables.up.sql` and `.down.sql`.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0004_teams_tables.up.sql"))
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0004_teams_tables.down.sql"))
            .await?;

        Ok(())
    }
}
