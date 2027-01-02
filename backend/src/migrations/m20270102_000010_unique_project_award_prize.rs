//! Migration enforcing at most one winning project per `prize_id` in `project_awards`.

use sea_orm_migration::prelude::*;

/// Migration executing `sql/0010_unique_project_award_prize.up.sql` and `.down.sql`.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0010_unique_project_award_prize.up.sql"))
            .await?;

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(include_str!("sql/0010_unique_project_award_prize.down.sql"))
            .await?;

        Ok(())
    }
}
