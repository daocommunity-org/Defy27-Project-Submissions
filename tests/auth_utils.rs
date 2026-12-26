//! Integration tests for auth crypto, cookies, nonce verification, and CSRF/Origin checks.

mod common;

use axum::http::{HeaderMap, HeaderValue};
use axum_extra::extract::cookie::SameSite;
use chrono::{Duration, Utc};
use openidconnect::{Nonce, NonceVerifier};
use project_submission::errors::AppError;
use project_submission::middleware::auth::verify_csrf_and_origin;
use project_submission::models::sessions;
use project_submission::state::AppState;
use project_submission::utils::auth::cookies::{
    build_cookie, oauth_bind_cookie_name, session_cookie_name,
};
use project_submission::utils::auth::crypto::{
    decrypt_pkce, encrypt_pkce, random_token, sha256_bytes,
};
use project_submission::utils::auth::google::HashedNonceVerifier;
use uuid::Uuid;

fn dummy_session(csrf_token: &str) -> sessions::Model {
    let now = Utc::now().fixed_offset();
    sessions::Model {
        id: Uuid::new_v4(),
        user_id: Uuid::new_v4(),
        token_hash: sha256_bytes("unused-token"),
        csrf_hash: sha256_bytes(csrf_token),
        allowlist_id: Some(Uuid::new_v4()),
        admin_access: None,
        created_at: now,
        expires_at: now + Duration::hours(24),
        revoked_at: None,
    }
}

async fn test_app_state() -> AppState {
    let (db, config) = common::setup_test_db().await;
    AppState::new(db, config)
}

#[test]
fn random_token_is_url_safe_and_unique() {
    let t1 = random_token(32);
    let t2 = random_token(32);

    // 32 random bytes base64url (no padding) encodes to 43 characters.
    assert_eq!(t1.len(), 43);
    assert_eq!(t2.len(), 43);
    assert_ne!(t1, t2);
    assert!(
        t1.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    );
}

#[test]
fn sha256_bytes_is_deterministic_and_32_bytes() {
    let a = sha256_bytes("hello");
    let b = sha256_bytes("hello");
    let c = sha256_bytes("world");

    assert_eq!(a.len(), 32);
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn pkce_encrypt_decrypt_round_trip_and_failure_modes() {
    let secret = "strong-test-secret-for-aes-gcm";
    let verifier = "pkce-verifier-value-1234567890";

    let ct1 = encrypt_pkce(secret, verifier).expect("encrypt failed");
    let ct2 = encrypt_pkce(secret, verifier).expect("second encrypt failed");

    // Randomized 12-byte nonce must produce distinct ciphertexts.
    assert_ne!(ct1, ct2);
    assert_eq!(
        decrypt_pkce(secret, &ct1).expect("decrypt failed"),
        verifier
    );
    assert_eq!(
        decrypt_pkce(secret, &ct2).expect("decrypt failed"),
        verifier
    );

    // Wrong key fails.
    assert!(decrypt_pkce("wrong-secret", &ct1).is_err());

    // Tampered ciphertext fails authentication tag check.
    let mut tampered = ct1.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 0xFF;
    assert!(decrypt_pkce(secret, &tampered).is_err());

    // Truncated ciphertext (< 12-byte nonce) fails.
    assert!(decrypt_pkce(secret, &[1, 2, 3]).is_err());
}

#[test]
fn cookie_names_and_attributes_respect_secure_flag() {
    assert_eq!(session_cookie_name(true), "__Host-hackathon_session");
    assert_eq!(session_cookie_name(false), "hackathon_session");
    assert_eq!(oauth_bind_cookie_name(true), "__Host-oauth_bind");
    assert_eq!(oauth_bind_cookie_name(false), "oauth_bind");

    let prod = build_cookie("__Host-hackathon_session", "tok", 86_400, true);
    assert_eq!(prod.name(), "__Host-hackathon_session");
    assert_eq!(prod.value(), "tok");
    assert_eq!(prod.http_only(), Some(true));
    assert_eq!(prod.secure(), Some(true));
    assert_eq!(prod.same_site(), Some(SameSite::Lax));
    assert_eq!(prod.path(), Some("/"));
    assert_eq!(prod.domain(), None);
    assert_eq!(prod.max_age(), Some(time::Duration::seconds(86_400)));

    let dev = build_cookie("hackathon_session", "tok", 0, false);
    assert_eq!(dev.secure(), Some(false));
    assert_eq!(dev.http_only(), Some(true));
    assert_eq!(dev.max_age(), Some(time::Duration::seconds(0)));
}

#[test]
fn hashed_nonce_verifier_accepts_match_and_rejects_mismatch_or_missing() {
    let raw_nonce = "random-oidc-nonce-value";
    let expected_hash = sha256_bytes(raw_nonce);

    assert!(
        HashedNonceVerifier(&expected_hash)
            .verify(Some(&Nonce::new(raw_nonce.to_string())))
            .is_ok()
    );
    assert!(
        HashedNonceVerifier(&expected_hash)
            .verify(Some(&Nonce::new("different-nonce".to_string())))
            .is_err()
    );
    assert!(HashedNonceVerifier(&expected_hash).verify(None).is_err());
}

#[tokio::test]
async fn verify_csrf_and_origin_accepts_exact_origin_and_valid_referer() {
    let state = test_app_state().await;
    let csrf = "valid-csrf-token";
    let session = dummy_session(csrf);

    // Exact Origin match.
    let mut headers = HeaderMap::new();
    headers.insert("origin", HeaderValue::from_static("http://localhost:5173"));
    headers.insert("x-csrf-token", HeaderValue::from_static("valid-csrf-token"));
    assert!(verify_csrf_and_origin(&headers, &state, &session).is_ok());

    // Valid Referer fallback when Origin is absent (exact, path, query, fragment).
    for valid_referer in [
        "http://localhost:5173",
        "http://localhost:5173/",
        "http://localhost:5173/dashboard/projects",
        "http://localhost:5173?tab=profile",
        "http://localhost:5173#top",
    ] {
        let mut h = HeaderMap::new();
        h.insert("referer", HeaderValue::from_static(valid_referer));
        h.insert("x-csrf-token", HeaderValue::from_static("valid-csrf-token"));
        assert!(
            verify_csrf_and_origin(&h, &state, &session).is_ok(),
            "expected referer `{valid_referer}` to be accepted"
        );
    }
}

#[tokio::test]
async fn verify_csrf_and_origin_blocks_missing_spoofed_and_prefix_bypass() {
    let state = test_app_state().await;
    let csrf = "valid-csrf-token";
    let session = dummy_session(csrf);

    // Missing Origin and Referer.
    let mut headers = HeaderMap::new();
    headers.insert("x-csrf-token", HeaderValue::from_static("valid-csrf-token"));
    assert!(matches!(
        verify_csrf_and_origin(&headers, &state, &session),
        Err(AppError::CsrfInvalid(_))
    ));

    // Spoofed/prefix-bypass Origins must be rejected.
    for bad_origin in [
        "http://localhost:5173.evil.com",
        "http://localhost:51730",
        "http://localhost:5173/",
        "https://evil.example.com",
    ] {
        let mut h = HeaderMap::new();
        h.insert("origin", HeaderValue::from_static(bad_origin));
        h.insert("x-csrf-token", HeaderValue::from_static("valid-csrf-token"));
        assert!(
            matches!(
                verify_csrf_and_origin(&h, &state, &session),
                Err(AppError::CsrfInvalid(_))
            ),
            "expected origin `{bad_origin}` to be rejected"
        );
    }

    // Prefix-bypass Referers must be rejected.
    for bad_referer in [
        "http://localhost:5173.evil.com/page",
        "http://localhost:51730/page",
        "https://evil.example.com/",
    ] {
        let mut h = HeaderMap::new();
        h.insert("referer", HeaderValue::from_static(bad_referer));
        h.insert("x-csrf-token", HeaderValue::from_static("valid-csrf-token"));
        assert!(
            matches!(
                verify_csrf_and_origin(&h, &state, &session),
                Err(AppError::CsrfInvalid(_))
            ),
            "expected referer `{bad_referer}` to be rejected"
        );
    }

    // Invalid Origin must NOT fall back to a valid Referer.
    let mut h = HeaderMap::new();
    h.insert("origin", HeaderValue::from_static("https://evil.com"));
    h.insert(
        "referer",
        HeaderValue::from_static("http://localhost:5173/dashboard"),
    );
    h.insert("x-csrf-token", HeaderValue::from_static("valid-csrf-token"));
    assert!(matches!(
        verify_csrf_and_origin(&h, &state, &session),
        Err(AppError::CsrfInvalid(_))
    ));

    // Missing, empty, and mismatched CSRF tokens must be rejected.
    for bad_csrf in [None, Some(""), Some("wrong-csrf-token")] {
        let mut h = HeaderMap::new();
        h.insert("origin", HeaderValue::from_static("http://localhost:5173"));
        if let Some(tok) = bad_csrf {
            h.insert("x-csrf-token", HeaderValue::from_static(tok));
        }
        assert!(matches!(
            verify_csrf_and_origin(&h, &state, &session),
            Err(AppError::CsrfInvalid(_))
        ));
    }
}
