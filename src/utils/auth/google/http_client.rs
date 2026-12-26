//! SSRF-safe async HTTP client builder for Google OIDC requests.

use std::time::Duration;

use openidconnect::reqwest as oidc_reqwest;

const OIDC_CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const OIDC_REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// Builds an SSRF-safe async HTTP client (no automatic redirects, bounded timeouts) for OIDC requests.
pub fn build_oidc_http_client() -> Result<oidc_reqwest::Client, String> {
    oidc_reqwest::ClientBuilder::new()
        .redirect(oidc_reqwest::redirect::Policy::none())
        .connect_timeout(OIDC_CONNECT_TIMEOUT)
        .timeout(OIDC_REQUEST_TIMEOUT)
        .build()
        .map_err(|e| format!("failed to build OIDC HTTP client: {e}"))
}
