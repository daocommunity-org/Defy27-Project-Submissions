//! Service logic for initiating Google OAuth 2.0 / OIDC login.

use chrono::{Duration, Utc};
use sea_orm::{DatabaseConnection, Set};
use uuid::Uuid;

use crate::config::Config;
use crate::errors::{AppError, AppResult};
use crate::models::oauth_login_attempts;
use crate::repositories::auth as auth_repo;
use crate::utils::auth::crypto::{encrypt_pkce, pkce_challenge, random_token, sha256_bytes};

const GOOGLE_AUTH_ENDPOINT: &str = "https://accounts.google.com/o/oauth2/v2/auth";

/// Result of starting a Google OAuth login attempt.
pub struct GoogleStartResult {
    /// Redirect URL to Google's authorization endpoint.
    pub auth_url: String,
    /// Browser-binding secret to store in the `oauth_bind` cookie.
    pub browser_binding: String,
}

/// Creates a persisted `oauth_login_attempts` row and returns the Google OAuth URL.
pub async fn start_google_login(
    db: &DatabaseConnection,
    config: &Config,
) -> AppResult<GoogleStartResult> {
    if config.google_client_id.is_empty() || config.google_client_secret.is_empty() {
        return Err(AppError::ServiceUnavailable(
            "Google OAuth is not configured".to_string(),
        ));
    }

    let oauth_state = random_token(32);
    let nonce = random_token(32);
    let pkce_verifier = random_token(48);
    let browser_binding = random_token(32);

    let pkce_ciphertext =
        encrypt_pkce(&config.oauth_pkce_key, &pkce_verifier).map_err(AppError::Internal)?;

    let now = Utc::now().fixed_offset();
    let attempt = oauth_login_attempts::ActiveModel {
        id: Set(Uuid::new_v4()),
        state_hash: Set(sha256_bytes(&oauth_state)),
        browser_binding_hash: Set(sha256_bytes(&browser_binding)),
        nonce_hash: Set(sha256_bytes(&nonce)),
        pkce_ciphertext: Set(pkce_ciphertext),
        created_at: Set(now),
        expires_at: Set(now + Duration::minutes(10)),
        consumed_at: Set(None),
    };

    auth_repo::insert_oauth_attempt(db, attempt).await?;

    let challenge = pkce_challenge(&pkce_verifier);
    let auth_url = reqwest::Url::parse_with_params(
        GOOGLE_AUTH_ENDPOINT,
        &[
            ("client_id", config.google_client_id.as_str()),
            ("redirect_uri", config.google_redirect_uri.as_str()),
            ("response_type", "code"),
            ("scope", "openid email profile"),
            ("state", oauth_state.as_str()),
            ("nonce", nonce.as_str()),
            ("code_challenge", challenge.as_str()),
            ("code_challenge_method", "S256"),
        ],
    )
    .map_err(|e| AppError::Internal(format!("failed to build Google auth URL: {e}")))?
    .to_string();

    Ok(GoogleStartResult {
        auth_url,
        browser_binding,
    })
}
