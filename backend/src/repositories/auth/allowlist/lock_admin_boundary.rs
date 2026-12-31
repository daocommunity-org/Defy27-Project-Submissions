//! Transaction-scoped PostgreSQL advisory lock serializing `bootstrap_admin` against allowlist writes.

use sea_orm::{ConnectionTrait, DbErr};

const ADMIN_ALLOWLIST_BOUNDARY_LOCK: i64 = 727_002;

/// Acquires a transaction-scoped advisory lock separating singleton `admin_login_allowlist`
/// bootstrap/rotation (`exclusive = true`) from non-admin `allowlist` writes (`exclusive = false`).
///
/// Using a shared lock for allowlist mutations lets concurrent `OC` requests proceed in parallel
/// while strictly preventing TOCTOU dual-role races with `bootstrap_admin --rotate`, even when
/// `admin_login_allowlist` has zero rows.
pub async fn lock_admin_allowlist_boundary<C: ConnectionTrait>(
    txn: &C,
    exclusive: bool,
) -> Result<(), DbErr> {
    let sql = if exclusive {
        format!("SELECT pg_advisory_xact_lock({ADMIN_ALLOWLIST_BOUNDARY_LOCK})")
    } else {
        format!("SELECT pg_advisory_xact_lock_shared({ADMIN_ALLOWLIST_BOUNDARY_LOCK})")
    };
    txn.execute_unprepared(&sql).await?;
    Ok(())
}
