//! Service logic for initiating Google OAuth 2.0 / OIDC login.

use chrono::{Duration, Utc};
use openidconnect::core::CoreAuthenticationFlow;
use openidconnect::{CsrfToken, Nonce, PkceCodeChallenge, Scope};
use sea_orm::Set;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::oauth_login_attempts;
use crate::repositories::auth as auth_repo;
use crate::state::AppState;
use crate::utils::auth::crypto::{encrypt_pkce, random_token, sha256_bytes};

/// Result of starting a Google OAuth login attempt.
pub struct GoogleStartResult {
    /// Redirect URL to Google's authorization endpoint.
    pub auth_url: String,
    /// Browser-binding secret to store in the `oauth_bind` cookie.
    pub browser_binding: String,
}

/// Creates a persisted `oauth_login_attempts` row and returns the Google OAuth URL.
pub async fn start_google_login(state: &AppState) -> AppResult<GoogleStartResult> {
    if state.config.google_client_id.is_empty() || state.config.google_client_secret.is_empty() {
        return Err(AppError::ServiceUnavailable(
            "Google OAuth is not configured".to_string(),
        ));
    }

    let client = state
        .google_client()
        .await
        .map_err(AppError::ServiceUnavailable)?;

    let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();
    let csrf_state = CsrfToken::new_random();
    let nonce = Nonce::new_random();
    let browser_binding = random_token(32);

    let pkce_ciphertext = encrypt_pkce(&state.config.oauth_pkce_key, pkce_verifier.secret())
        .map_err(AppError::Internal)?;

    let now = Utc::now().fixed_offset();
    let attempt = oauth_login_attempts::ActiveModel {
        id: Set(Uuid::new_v4()),
        state_hash: Set(sha256_bytes(csrf_state.secret())),
        browser_binding_hash: Set(sha256_bytes(&browser_binding)),
        nonce_hash: Set(sha256_bytes(nonce.secret())),
        pkce_ciphertext: Set(pkce_ciphertext),
        created_at: Set(now),
        expires_at: Set(now + Duration::minutes(10)),
        consumed_at: Set(None),
    };

    auth_repo::insert_oauth_attempt(&state.db, attempt).await?;

    let state_for_url = csrf_state.clone();
    let nonce_for_url = nonce.clone();
    let (auth_url, _, _) = client
        .authorize_url(
            CoreAuthenticationFlow::AuthorizationCode,
            move || state_for_url,
            move || nonce_for_url,
        )
        .add_scope(Scope::new("email".to_string()))
        .add_scope(Scope::new("profile".to_string()))
        .set_pkce_challenge(pkce_challenge)
        .url();

    Ok(GoogleStartResult {
        auth_url: auth_url.to_string(),
        browser_binding,
    })
}
