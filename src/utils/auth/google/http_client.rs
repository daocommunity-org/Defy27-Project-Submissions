//! SSRF-safe async HTTP client builder for Google OIDC requests.

use openidconnect::reqwest as oidc_reqwest;

/// Builds an SSRF-safe async HTTP client (no automatic redirects) for OIDC requests.
pub fn build_oidc_http_client() -> Result<oidc_reqwest::Client, String> {
    oidc_reqwest::ClientBuilder::new()
        .redirect(oidc_reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| format!("failed to build OIDC HTTP client: {e}"))
}
