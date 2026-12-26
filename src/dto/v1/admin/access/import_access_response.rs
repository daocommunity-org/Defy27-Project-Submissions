//! Response body for `POST /api/v1/admin/access/import`.

use serde::Serialize;

use crate::dto::v1::admin::access::{ImportCounts, ImportRowResult};

/// Response returned by bulk participant allowlist imports.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportAccessResponse {
    /// Echoes whether the import ran in dry-run mode (no DB mutations).
    pub dry_run: bool,
    /// Aggregate outcome counts.
    pub counts: ImportCounts,
    /// Per-row outcome breakdown in request order.
    pub results: Vec<ImportRowResult>,
}
