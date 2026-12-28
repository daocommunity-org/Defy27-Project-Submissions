//! Transaction-scoped advisory lock serializing track deletion against project draft/submit writes.

use sea_orm::{ConnectionTrait, DbErr};

/// Advisory lock key preventing AB-BA deadlocks between `projects -> tracks` locks
/// in participant project writes and `tracks -> ON DELETE SET NULL projects` triggers
/// in `DELETE /api/v1/admin/tracks/{track_id}`.
const TRACK_PROJECT_BOUNDARY_LOCK_KEY: i64 = 727_005;

/// Acquires the track/project boundary lock for the current transaction.
///
/// - `exclusive = true`: used by `delete_track` (blocks concurrent project writes touching tracks).
/// - `exclusive = false`: used by `update_my_project` and `submit_my_project` (shared, full participant concurrency).
pub async fn lock_track_project_boundary<C: ConnectionTrait>(
    db: &C,
    exclusive: bool,
) -> Result<(), DbErr> {
    let sql = if exclusive {
        format!("SELECT pg_advisory_xact_lock({TRACK_PROJECT_BOUNDARY_LOCK_KEY})")
    } else {
        format!("SELECT pg_advisory_xact_lock_shared({TRACK_PROJECT_BOUNDARY_LOCK_KEY})")
    };

    db.execute_unprepared(&sql).await?;
    Ok(())
}
