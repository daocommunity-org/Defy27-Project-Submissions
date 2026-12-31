//! Detects PostgreSQL unique-constraint violations (`SQLSTATE 23505`).

use sea_orm::{DbErr, SqlErr};

/// Returns `true` when `err` represents a PostgreSQL unique-constraint violation.
pub fn is_unique_violation(err: &DbErr) -> bool {
    matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_)))
}
