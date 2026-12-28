//! Migration creating the `project_awards` join table for winner prize tags.

use sea_orm_migration::prelude::*;

/// Migration executing `sql/0007_project_awards.up.sql` and `.down.sql`.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0007_project_awards.up.sql"))
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0007_project_awards.down.sql"))
            .await?;

        Ok(())
    }
}
