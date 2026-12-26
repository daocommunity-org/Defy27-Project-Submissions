//! Request body for `POST /api/v1/admin/access`.

use serde::Deserialize;
use uuid::Uuid;
use validator::Validate;

use crate::models::enums::PlatformRole;

/// Payload for adding a single email to `allowlist` with an initial role.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateAccessRequest {
    /// Email address to allowlist (normalized with `trim().to_lowercase()`).
    #[validate(email(message = "Must be a valid email address"))]
    pub email: String,
    /// Role to assign (`PARTICIPANT`, `SPONSOR`, or `OC` for `ADMIN` actors only).
    pub role: PlatformRole,
    /// Required when `role == SPONSOR`; must be omitted/`null` otherwise.
    pub sponsor_id: Option<Uuid>,
}
