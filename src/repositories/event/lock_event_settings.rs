//! Transaction-scoped advisory lock serializing singleton `event_settings` writes.

use sea_orm::{ConnectionTrait, DbErr, Statement};

const EVENT_SETTINGS_LOCK_KEY: i64 = 727_003;

/// Acquires an exclusive transaction-scoped advisory lock for `event_settings` initialization/updates.
///
/// Canonical global lock order to prevent AB-BA deadlocks:
/// `727_003` -> `727_002` -> `admin_login_allowlist` (`FOR UPDATE`) -> `event_settings` (`FOR UPDATE`).
pub async fn lock_event_settings<C: ConnectionTrait>(db: &C) -> Result<(), DbErr> {
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT pg_advisory_xact_lock($1)",
        [EVENT_SETTINGS_LOCK_KEY.into()],
    ))
    .await?;
    Ok(())
}
