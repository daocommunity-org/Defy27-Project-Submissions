//! Response body for `GET /api/v1/auth/csrf`.

use serde::Serialize;

/// Response body for `GET /api/v1/auth/csrf`.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CsrfResponse {
    /// Newly rotated CSRF token for unsafe requests.
    pub csrf_token: String,
}
