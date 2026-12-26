//! Request body for `PATCH /api/v1/admin/access/{accessId}/email`.

use serde::Deserialize;
use validator::Validate;

/// Payload for correcting the email of an **unbound** (`user_id IS NULL`) active allowlist entry.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateAccessEmailRequest {
    /// Corrected email address (max 254 chars; normalized with `trim().to_lowercase()`).
    #[validate(
        length(max = 254, message = "Must be at most 254 characters"),
        email(message = "Must be a valid email address")
    )]
    pub email: String,
    /// Audited reason for the email correction (`1..=500` chars).
    #[validate(length(min = 1, max = 500, message = "Must be between 1 and 500 characters"))]
    pub reason: String,
}
