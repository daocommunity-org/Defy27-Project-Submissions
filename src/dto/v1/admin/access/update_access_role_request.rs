//! Request body for `PATCH /api/v1/admin/access/{accessId}`.

use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

use crate::models::enums::PlatformRole;

/// Payload for changing an allowlist entry's role (`ADMIN` only).
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateAccessRoleRequest {
    /// Target role (`PARTICIPANT`, `SPONSOR`, or `OC`; never `ADMIN`).
    pub role: PlatformRole,
    /// Required when `role == SPONSOR`; must be omitted/`null` otherwise.
    pub sponsor_id: Option<Uuid>,
    /// Audited reason for the role change (`1..=500` chars).
    #[validate(length(min = 1, max = 500, message = "Must be between 1 and 500 characters"))]
    pub reason: String,
}
