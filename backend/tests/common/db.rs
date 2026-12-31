//! Test database connection and one-time migration bootstrap.

use project_submission::config::Config;
use project_submission::migrations::{Migrator, MigratorTrait};
use project_submission::utils::db::connect_db;
use sea_orm::DatabaseConnection;
use tokio::sync::OnceCell;

use super::config::test_config;

static MIGRATED: OnceCell<()> = OnceCell::const_new();

/// Connects to PostgreSQL and ensures pending migrations have run once per test binary.
pub async fn setup_test_db() -> (DatabaseConnection, Config) {
    let config = test_config();
    let db = connect_db(&config.database_url).await;

    MIGRATED
        .get_or_init(|| async {
            Migrator::up(&db, None)
                .await
                .expect("failed to run test database migrations");
        })
        .await;

    (db, config)
}
