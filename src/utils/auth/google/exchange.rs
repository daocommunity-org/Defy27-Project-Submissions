//! Exchanges a Google OAuth authorization code and verifies its OIDC ID token.

use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode, decode_header};
use serde::Deserialize;

use crate::config::Config;
use crate::utils::auth::crypto::sha256_bytes;
use crate::utils::auth::google::GoogleClaims;

const GOOGLE_TOKEN_ENDPOINT: &str = "https://oauth2.googleapis.com/token";
const GOOGLE_JWKS_ENDPOINT: &str = "https://www.googleapis.com/oauth2/v3/certs";

#[derive(Deserialize)]
struct TokenResponse {
    id_token: Option<String>,
}

#[derive(Deserialize)]
struct JwksResponse {
    keys: Vec<JwkKey>,
}

#[derive(Deserialize)]
struct JwkKey {
    kid: Option<String>,
    n: Option<String>,
    e: Option<String>,
}

#[derive(Deserialize)]
struct RawIdTokenClaims {
    iss: String,
    sub: String,
    email: Option<String>,
    email_verified: Option<bool>,
    name: Option<String>,
    picture: Option<String>,
    nonce: Option<String>,
}

/// Exchanges an authorization `code` with Google and cryptographically verifies the OIDC `id_token`.
pub async fn exchange_and_verify_google_code(
    config: &Config,
    code: &str,
    pkce_verifier: &str,
    expected_nonce_hash: &[u8],
) -> Result<GoogleClaims, String> {
    let client = reqwest::Client::new();

    let token_res = client
        .post(GOOGLE_TOKEN_ENDPOINT)
        .form(&[
            ("code", code),
            ("client_id", config.google_client_id.as_str()),
            ("client_secret", config.google_client_secret.as_str()),
            ("redirect_uri", config.google_redirect_uri.as_str()),
            ("code_verifier", pkce_verifier),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await
        .map_err(|e| format!("google token request failed: {e}"))?;

    if !token_res.status().is_success() {
        let status = token_res.status();
        let body = token_res.text().await.unwrap_or_default();
        return Err(format!("google token exchange returned {status}: {body}"));
    }

    let token_body: TokenResponse = token_res
        .json()
        .await
        .map_err(|e| format!("invalid google token response: {e}"))?;

    let id_token = token_body
        .id_token
        .ok_or_else(|| "google response missing id_token".to_string())?;

    let header = decode_header(&id_token).map_err(|e| format!("invalid id_token header: {e}"))?;
    let kid = header
        .kid
        .ok_or_else(|| "id_token header missing kid".to_string())?;

    let jwks: JwksResponse = client
        .get(GOOGLE_JWKS_ENDPOINT)
        .send()
        .await
        .map_err(|e| format!("failed to fetch google jwks: {e}"))?
        .json()
        .await
        .map_err(|e| format!("invalid google jwks response: {e}"))?;

    let jwk = jwks
        .keys
        .into_iter()
        .find(|k| k.kid.as_deref() == Some(&kid))
        .ok_or_else(|| "matching google jwk not found".to_string())?;

    let n = jwk.n.ok_or_else(|| "jwk missing n".to_string())?;
    let e = jwk.e.ok_or_else(|| "jwk missing e".to_string())?;
    let decoding_key = DecodingKey::from_rsa_components(&n, &e)
        .map_err(|err| format!("invalid rsa jwk: {err}"))?;

    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_audience(&[config.google_client_id.as_str()]);
    validation.set_issuer(&["https://accounts.google.com", "accounts.google.com"]);

    let token_data = decode::<RawIdTokenClaims>(&id_token, &decoding_key, &validation)
        .map_err(|err| format!("id_token verification failed: {err}"))?;

    let claims = token_data.claims;

    let nonce = claims
        .nonce
        .ok_or_else(|| "id_token missing nonce".to_string())?;
    if sha256_bytes(&nonce) != expected_nonce_hash {
        return Err("id_token nonce mismatch".to_string());
    }

    if claims.email_verified != Some(true) {
        return Err("google email is not verified".to_string());
    }

    let email = claims
        .email
        .map(|e| e.trim().to_lowercase())
        .filter(|e| !e.is_empty())
        .ok_or_else(|| "id_token missing email".to_string())?;

    let issuer = if claims.iss == "accounts.google.com" {
        "https://accounts.google.com".to_string()
    } else {
        claims.iss
    };

    Ok(GoogleClaims {
        issuer,
        subject: claims.sub,
        email,
        name: claims.name,
        picture: claims.picture,
    })
}
