//! Response DTO for admin user disable/enable kill-switch endpoints.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

/// Result returned by `POST /api/v1/admin/users/{user_id}/disable` and `/enable`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminUserStatusDto {
    /// User UUID.
    pub id: Uuid,
    /// Normalized user email.
    pub email: String,
    /// Display name.
    pub display_name: String,
    /// Disable timestamp (`null` when active).
    pub disabled_at: Option<DateTime<FixedOffset>>,
    /// Last update timestamp.
    pub updated_at: DateTime<FixedOffset>,
    /// Operator user UUID who last updated this account.
    pub updated_by: Option<Uuid>,
    /// Number of active sessions revoked by this operation (`0` for `/enable`).
    pub revoked_sessions: u64,
}
