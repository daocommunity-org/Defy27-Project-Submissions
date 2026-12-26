//! Exchanges a Google OAuth authorization code and verifies its OIDC ID token via `openidconnect`.

use openidconnect::{AuthorizationCode, ClaimsVerificationError, PkceCodeVerifier, TokenResponse};

use crate::state::AppState;
use crate::utils::auth::google::{GoogleClaims, HashedNonceVerifier};

/// Exchanges an authorization `code` with Google and cryptographically verifies the OIDC `id_token`.
///
/// If verification fails against the cached JWKS (e.g. after a Google key rotation), refreshes
/// the OIDC client metadata once and retries verification on the same `id_token`.
pub async fn exchange_and_verify_google_code(
    state: &AppState,
    code: &str,
    pkce_verifier: &str,
    expected_nonce_hash: &[u8],
) -> Result<GoogleClaims, String> {
    let client = state.google_client().await?;

    let token_response = client
        .exchange_code(AuthorizationCode::new(code.to_string()))
        .map_err(|e| format!("failed to build token exchange request: {e}"))?
        .set_pkce_verifier(PkceCodeVerifier::new(pkce_verifier.to_string()))
        .request_async(&state.oidc_http_client)
        .await
        .map_err(|e| format!("google token exchange failed: {e}"))?;

    let id_token = token_response
        .id_token()
        .ok_or_else(|| "google response missing id_token".to_string())?;

    let claims = match id_token.claims(
        &client.id_token_verifier(),
        HashedNonceVerifier(expected_nonce_hash),
    ) {
        Ok(c) => c,
        Err(ClaimsVerificationError::SignatureVerification(_)) => {
            let fresh_client = state.refresh_google_client().await?;
            id_token
                .claims(
                    &fresh_client.id_token_verifier(),
                    HashedNonceVerifier(expected_nonce_hash),
                )
                .map_err(|e| format!("id_token verification failed after JWKS refresh: {e}"))?
        }
        Err(e) => return Err(format!("id_token verification failed: {e}")),
    };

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
        .map(|p| p.as_str().trim())
        .filter(|p| {
            p.starts_with("https://") && p.len() <= 2048 && !p.chars().any(char::is_control)
        })
        .map(str::to_string);

    Ok(GoogleClaims {
        issuer: claims.issuer().as_str().to_string(),
        subject: claims.subject().as_str().to_string(),
        email,
        name,
        picture,
    })
}
