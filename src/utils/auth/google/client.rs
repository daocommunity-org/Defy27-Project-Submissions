//! Shared Google OIDC client builder using `openidconnect` discovery.

use openidconnect::core::{CoreClient, CoreProviderMetadata};
use openidconnect::{
    ClientId, ClientSecret, EndpointMaybeSet, EndpointNotSet, EndpointSet, IssuerUrl, RedirectUrl,
    reqwest as oidc_reqwest,
};

use crate::config::Config;

const GOOGLE_ISSUER: &str = "https://accounts.google.com";

/// Concrete `openidconnect::core::CoreClient` type returned from Google OIDC discovery.
pub type GoogleOidcClient = CoreClient<
    EndpointSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointMaybeSet,
    EndpointMaybeSet,
>;

/// Discovers Google's OIDC metadata/JWKS and constructs a configured [`GoogleOidcClient`].
pub async fn build_google_client(
    config: &Config,
    http_client: &oidc_reqwest::Client,
) -> Result<GoogleOidcClient, String> {
    let issuer = IssuerUrl::new(GOOGLE_ISSUER.to_string())
        .map_err(|e| format!("invalid Google issuer URL: {e}"))?;

    let metadata = CoreProviderMetadata::discover_async(issuer, http_client)
        .await
        .map_err(|e| format!("Google OIDC discovery failed: {e}"))?;

    let redirect_url = RedirectUrl::new(config.google_redirect_uri.clone())
        .map_err(|e| format!("invalid Google redirect URI: {e}"))?;

    let client = CoreClient::from_provider_metadata(
        metadata,
        ClientId::new(config.google_client_id.clone()),
        Some(ClientSecret::new(config.google_client_secret.clone())),
    )
    .set_redirect_uri(redirect_url);

    Ok(client)
}
