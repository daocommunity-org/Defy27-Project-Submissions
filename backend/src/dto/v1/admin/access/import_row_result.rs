//! Per-row result entry for `POST /api/v1/admin/access/import`.

use serde::Serialize;

use crate::dto::v1::admin::access::ImportOutcome;

/// Result entry for a single email in a bulk participant import.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportRowResult {
    /// Normalized or trimmed input email.
    pub email: String,
    /// Classification outcome.
    pub outcome: ImportOutcome,
}
