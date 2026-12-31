//! Aggregate outcome counts for `POST /api/v1/admin/access/import`.

use serde::Serialize;

/// Summary counters for a bulk participant import.
#[derive(Debug, Default, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportCounts {
    /// Number of `CREATED` rows.
    pub created: usize,
    /// Number of `ALREADY_ACTIVE` rows.
    pub already_active: usize,
    /// Number of `DUPLICATE_INPUT` rows.
    pub duplicate_input: usize,
    /// Number of `INVALID_EMAIL` rows.
    pub invalid_email: usize,
    /// Number of `REVOKED_EXISTS` rows.
    pub revoked_exists: usize,
    /// Number of `ROLE_CONFLICT` rows.
    pub role_conflict: usize,
}
