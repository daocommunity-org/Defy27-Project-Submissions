//! Per-row classification enum for bulk allowlist imports.

use serde::Serialize;

/// Outcome classification for each email submitted to `POST /api/v1/admin/access/import`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ImportOutcome {
    /// Row was created (or would be created in `dryRun` mode).
    Created,
    /// Email already holds an active `PARTICIPANT` entry.
    AlreadyActive,
    /// Duplicate email appeared earlier in the same request batch.
    DuplicateInput,
    /// Email failed format validation.
    InvalidEmail,
    /// Email exists as a revoked allowlist entry (never silently restored).
    RevokedExists,
    /// Email holds an active `OC`, `SPONSOR`, or `ADMIN` entry.
    RoleConflict,
}
