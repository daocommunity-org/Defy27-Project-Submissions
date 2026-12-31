//! Filter options for paginated `allowlist` queries.

use uuid::Uuid;

use crate::models::enums::PlatformRole;

/// Filter and pagination criteria for [`super::list_allowlist`].
#[derive(Debug, Clone)]
pub struct AllowlistFilter {
    /// Optional case-insensitive email substring filter.
    pub q: Option<String>,
    /// Roles the caller is permitted to view (always non-empty for staff).
    pub allowed_roles: Vec<PlatformRole>,
    /// Optional exact role filter (must already be validated against `allowed_roles`).
    pub role: Option<PlatformRole>,
    /// Optional active/revoked status filter (`Some(true)` = active, `Some(false)` = revoked).
    pub is_active: Option<bool>,
    /// Optional registration filter (`Some(true)` = `user_id IS NOT NULL`).
    pub registered: Option<bool>,
    /// Optional sponsor organization ID filter.
    pub sponsor_id: Option<Uuid>,
    /// 1-based page number.
    pub page: u64,
    /// Items per page (1..=100).
    pub limit: u64,
}
