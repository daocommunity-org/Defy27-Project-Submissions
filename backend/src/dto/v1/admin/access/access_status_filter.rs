//! Status filter enum for `GET /api/v1/admin/access`.

use serde::Deserialize;

/// Active/revoked filter for allowlist listing queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum AccessStatusFilter {
    /// Only unrevoked (`revoked_at IS NULL`) entries.
    #[serde(rename = "ACTIVE")]
    Active,
    /// Only revoked (`revoked_at IS NOT NULL`) entries.
    #[serde(rename = "REVOKED")]
    Revoked,
}
