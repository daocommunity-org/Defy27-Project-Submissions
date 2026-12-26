//! Request body for `POST /api/v1/admin/access/import`.

use serde::Deserialize;
use validator::Validate;

/// Payload for bulk-importing `PARTICIPANT` emails into `allowlist`.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ImportAccessRequest {
    /// Emails to import (`1..=1000` entries).
    #[validate(length(min = 1, max = 1000, message = "Provide between 1 and 1000 emails"))]
    pub emails: Vec<String>,
    /// When `true`, validates and classifies rows without writing to PostgreSQL.
    #[serde(default)]
    pub dry_run: bool,
}
