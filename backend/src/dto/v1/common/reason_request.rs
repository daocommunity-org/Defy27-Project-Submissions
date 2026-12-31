//! Shared request body carrying a mandatory audited operator `reason`.

use serde::Deserialize;
use validator::Validate;

/// Payload used by revoke and restore endpoints requiring an audited reason.
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReasonRequest {
    /// Operator-supplied reason (`1..=500` chars after trimming).
    #[validate(length(min = 1, max = 500, message = "Must be between 1 and 500 characters"))]
    pub reason: String,
}
