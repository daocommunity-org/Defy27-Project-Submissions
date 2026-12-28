//! Per-role allowlist breakdown DTO for `GET /api/v1/admin/stats`.

use serde::Serialize;

/// Allowlist entry counts for a single role.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleAllowlistStatsDto {
    /// Active (`revoked_at IS NULL`) entries.
    pub active: u64,
    /// Revoked (`revoked_at IS NOT NULL`) entries.
    pub revoked: u64,
    /// Active entries that have completed OAuth login (`user_id IS NOT NULL`).
    pub registered: u64,
}
