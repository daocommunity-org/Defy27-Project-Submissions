//! Query parameters for `GET /api/v1/admin/access`.

use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

use crate::dto::v1::admin::access::AccessStatusFilter;
use crate::models::enums::PlatformRole;

fn default_page() -> u64 {
    1
}

fn default_limit() -> u64 {
    25
}

/// Query string filters for listing allowlist entries.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ListAccessQuery {
    /// Optional case-insensitive email substring filter (max 200 chars).
    #[validate(length(max = 200, message = "Must be at most 200 characters"))]
    pub q: Option<String>,
    /// Optional exact role filter (`OC` may only request `PARTICIPANT` or `SPONSOR`).
    pub role: Option<PlatformRole>,
    /// Optional active/revoked status filter.
    pub status: Option<AccessStatusFilter>,
    /// Optional registration filter (`true` if `user_id IS NOT NULL`).
    pub registered: Option<bool>,
    /// Optional sponsor organization ID filter.
    pub sponsor_id: Option<Uuid>,
    /// 1-based page number (defaults to `1`).
    #[validate(range(min = 1, message = "Must be at least 1"))]
    #[serde(default = "default_page")]
    pub page: u64,
    /// Items per page, `1..=100` (defaults to `25`).
    #[validate(range(min = 1, max = 100, message = "Must be between 1 and 100"))]
    #[serde(default = "default_limit")]
    pub limit: u64,
}
