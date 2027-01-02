//! Allowlist entry response DTO.

use chrono::{DateTime, FixedOffset};
use serde::Serialize;
use uuid::Uuid;

use crate::models::allowlist;
use crate::models::enums::PlatformRole;

/// JSON representation of an `allowlist` entry including standard audit columns.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccessEntryDto {
    /// Allowlist entry UUID.
    pub id: Uuid,
    /// Normalized allowlisted email address.
    pub email: String,
    /// Assigned platform role (`PARTICIPANT`, `SPONSOR`, or `OC`).
    pub role: PlatformRole,
    /// Linked sponsor organization UUID (present only when `role == SPONSOR`).
    pub sponsor_id: Option<Uuid>,
    /// Bound user UUID (`None` until first Google sign-in).
    pub user_id: Option<Uuid>,
    /// Disabled timestamp of the bound user account (`None` when enabled or unbound).
    pub user_disabled_at: Option<DateTime<FixedOffset>>,
    /// Creation timestamp (UTC).
    pub created_at: DateTime<FixedOffset>,
    /// User UUID of the `ADMIN` or `OC` who added the entry.
    pub created_by: Uuid,
    /// Last update timestamp (UTC).
    pub updated_at: DateTime<FixedOffset>,
    /// User UUID of the actor who last modified the entry (or bound it during OAuth).
    pub updated_by: Option<Uuid>,
    /// Soft-revocation timestamp (`None` when active).
    pub revoked_at: Option<DateTime<FixedOffset>>,
}

impl From<allowlist::Model> for AccessEntryDto {
    fn from(model: allowlist::Model) -> Self {
        Self {
            id: model.id,
            email: model.email,
            role: model.role,
            sponsor_id: model.sponsor_id,
            user_id: model.user_id,
            user_disabled_at: None,
            created_at: model.created_at,
            created_by: model.created_by,
            updated_at: model.updated_at,
            updated_by: model.updated_by,
            revoked_at: model.revoked_at,
        }
    }
}
