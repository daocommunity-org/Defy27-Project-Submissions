//! Aggregate allowlist statistics DTO for `GET /api/v1/admin/stats`.

use serde::Serialize;

use crate::dto::v1::admin::stats::RoleAllowlistStatsDto;

/// Allowlist statistics scoped to the caller's role (`oc` omitted for `OC` callers).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AllowlistStatsDto {
    /// Total active entries visible to the caller.
    pub total_active: u64,
    /// Total revoked entries visible to the caller.
    pub total_revoked: u64,
    /// Total registered active entries visible to the caller.
    pub total_registered: u64,
    /// `PARTICIPANT` breakdown.
    pub participant: RoleAllowlistStatsDto,
    /// `SPONSOR` breakdown.
    pub sponsor: RoleAllowlistStatsDto,
    /// `OC` breakdown (only returned to root `ADMIN`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oc: Option<RoleAllowlistStatsDto>,
}
