//! Migration creating `project_status`, `deployment_network`, `projects`, and `project_sponsor_applications`.

use sea_orm_migration::prelude::*;

/// Migration executing `sql/0006_projects_and_submissions.up.sql` and `.down.sql`.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0006_projects_and_submissions.up.sql"))
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0006_projects_and_submissions.down.sql"))
            .await?;

        Ok(())
    }
}
