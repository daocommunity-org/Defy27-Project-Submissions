//! Exchanges a Google OAuth authorization code and verifies its OIDC ID token via `openidconnect`.

use openidconnect::{AuthorizationCode, PkceCodeVerifier, TokenResponse, reqwest as oidc_reqwest};

use crate::utils::auth::google::{GoogleClaims, GoogleOidcClient, HashedNonceVerifier};

/// Exchanges an authorization `code` with Google and cryptographically verifies the OIDC `id_token`.
pub async fn exchange_and_verify_google_code(
    client: &GoogleOidcClient,
    http_client: &oidc_reqwest::Client,
    code: &str,
    pkce_verifier: &str,
    expected_nonce_hash: &[u8],
) -> Result<GoogleClaims, String> {
    let token_response = client
        .exchange_code(AuthorizationCode::new(code.to_string()))
        .map_err(|e| format!("failed to build token exchange request: {e}"))?
        .set_pkce_verifier(PkceCodeVerifier::new(pkce_verifier.to_string()))
        .request_async(http_client)
        .await
        .map_err(|e| format!("google token exchange failed: {e}"))?;

    let id_token = token_response
        .id_token()
        .ok_or_else(|| "google response missing id_token".to_string())?;

    let id_token_verifier = client.id_token_verifier();
    let claims = id_token
        .claims(&id_token_verifier, HashedNonceVerifier(expected_nonce_hash))
        .map_err(|e| format!("id_token verification failed: {e}"))?;

    if claims.email_verified() != Some(true) {
        return Err("google email is not verified".to_string());
    }

    let email = claims
        .email()
        .map(|e| e.as_str().trim().to_lowercase())
        .filter(|e| !e.is_empty())
        .ok_or_else(|| "id_token missing email".to_string())?;

    let name = claims
        .name()
        .and_then(|localized| localized.get(None))
        .map(|n| n.as_str().to_string());

    let picture = claims
        .picture()
        .and_then(|localized| localized.get(None))
        .map(|p| p.as_str().to_string());

    Ok(GoogleClaims {
        issuer: claims.issuer().as_str().to_string(),
        subject: claims.subject().as_str().to_string(),
        email,
        name,
        picture,
    })
}
