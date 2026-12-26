//! Dedicated adversarial security and vulnerability integration tests.

mod common;

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, HeaderValue, Request, StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::post;
use chrono::{Duration, Utc};
use project_submission::errors::AppError;
use project_submission::middleware::auth::verify_csrf_and_origin;
use project_submission::middleware::validate::ValidatedJson;
use project_submission::models::enums::PlatformRole;
use project_submission::models::{allowlist, sessions, users};
use project_submission::repositories::auth as auth_repo;
use project_submission::routes::create_router;
use project_submission::state::AppState;
use project_submission::utils::auth::crypto::{ct_eq, random_token, sha256_bytes};
use sea_orm::{ColumnTrait, EntityTrait, QueryFilter, Set, TransactionTrait};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ProfileUpdate {
    #[validate(length(min = 1, max = 100))]
    display_name: String,
}

async fn update_profile(ValidatedJson(body): ValidatedJson<ProfileUpdate>) -> impl IntoResponse {
    (StatusCode::OK, axum::Json(body))
}

async fn build_app() -> (Router, sea_orm::DatabaseConnection, AppState) {
    let (db, config) = common::setup_test_db().await;
    let state = AppState::new(db.clone(), config);
    (create_router(state.clone()), db, state)
}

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

#[test]
fn ct_eq_behaves_correctly_for_equal_differing_and_mismatched_lengths() {
    assert!(ct_eq(b"", b""));
    assert!(ct_eq(b"abcdef", b"abcdef"));
    assert!(!ct_eq(b"abcdef", b"abcdeg"));
    assert!(!ct_eq(b"abcdef", b"abcde"));
    assert!(!ct_eq(b"abcde", b"abcdef"));
}

#[tokio::test]
async fn csrf_blocks_duplicate_origin_referer_and_csrf_header_smuggling() {
    let (_, _, state) = build_app().await;
    let csrf = "valid-csrf-token";
    let session = dummy_session(csrf);

    // Duplicate Origin headers.
    let mut dup_origin = HeaderMap::new();
    dup_origin.append("origin", HeaderValue::from_static("http://localhost:5173"));
    dup_origin.append("origin", HeaderValue::from_static("https://evil.example"));
    dup_origin.insert("x-csrf-token", HeaderValue::from_static(csrf));
    assert!(matches!(
        verify_csrf_and_origin(&dup_origin, &state, &session),
        Err(AppError::CsrfInvalid(_))
    ));

    // Duplicate Referer headers.
    let mut dup_referer = HeaderMap::new();
    dup_referer.append(
        "referer",
        HeaderValue::from_static("http://localhost:5173/home"),
    );
    dup_referer.append(
        "referer",
        HeaderValue::from_static("https://evil.example/attack"),
    );
    dup_referer.insert("x-csrf-token", HeaderValue::from_static(csrf));
    assert!(matches!(
        verify_csrf_and_origin(&dup_referer, &state, &session),
        Err(AppError::CsrfInvalid(_))
    ));

    // Duplicate X-CSRF-Token headers.
    let mut dup_csrf = HeaderMap::new();
    dup_csrf.insert("origin", HeaderValue::from_static("http://localhost:5173"));
    dup_csrf.append("x-csrf-token", HeaderValue::from_static(csrf));
    dup_csrf.append("x-csrf-token", HeaderValue::from_static("forged"));
    assert!(matches!(
        verify_csrf_and_origin(&dup_csrf, &state, &session),
        Err(AppError::CsrfInvalid(_))
    ));

    // Non-UTF-8 Origin header.
    let mut bad_utf8 = HeaderMap::new();
    bad_utf8.insert("origin", HeaderValue::from_bytes(b"\xff\xfe").unwrap());
    bad_utf8.insert("x-csrf-token", HeaderValue::from_static(csrf));
    assert!(matches!(
        verify_csrf_and_origin(&bad_utf8, &state, &session),
        Err(AppError::CsrfInvalid(_))
    ));

    // Userinfo / scheme mismatch origin spoofing.
    for spoofed in ["http://localhost:5173@evil.com", "https://localhost:5173"] {
        let mut h = HeaderMap::new();
        h.insert("origin", HeaderValue::from_static(spoofed));
        h.insert("x-csrf-token", HeaderValue::from_static(csrf));
        assert!(
            matches!(
                verify_csrf_and_origin(&h, &state, &session),
                Err(AppError::CsrfInvalid(_))
            ),
            "expected spoofed origin `{spoofed}` to be rejected"
        );
    }
}

#[tokio::test]
async fn auth_me_blocks_cookie_name_mismatch_and_empty_or_whitespace_tokens() {
    let (app, db, _) = build_app().await;
    let fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let bad_cookies = [
        format!("__Host-hackathon_session={}", fx.session_token),
        "hackathon_session=".to_string(),
        "hackathon_session=   ".to_string(),
    ];

    for cookie in bad_cookies {
        let req = Request::builder()
            .uri("/api/v1/auth/me")
            .header(header::COOKIE, &cookie)
            .body(Body::empty())
            .unwrap();
        let (status, _, body) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "cookie `{cookie}`");
        assert_eq!(
            common::parse_json(&body)["error"]["code"],
            "UNAUTHENTICATED"
        );
    }

    fx.cleanup(&db).await;
}

#[tokio::test]
async fn auth_me_blocks_cross_user_allowlist_session_mismatch() {
    let (app, db, _) = build_app().await;
    let victim = common::TestUserSession::create(&db, PlatformRole::Oc).await;
    let attacker = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    // Tamper attacker's session row to reference victim's allowlist entry.
    let now = Utc::now().fixed_offset();
    let forged_token = random_token(32);
    let forged_session = auth_repo::insert_session(
        &db,
        sessions::ActiveModel {
            id: Set(Uuid::new_v4()),
            user_id: Set(attacker.user.id),
            token_hash: Set(sha256_bytes(&forged_token)),
            csrf_hash: Set(sha256_bytes(&random_token(32))),
            allowlist_id: Set(Some(victim.allowlist.id)),
            admin_access: Set(None),
            created_at: Set(now),
            expires_at: Set(now + Duration::hours(24)),
            revoked_at: Set(None),
        },
    )
    .await
    .unwrap();

    let req = Request::builder()
        .uri("/api/v1/auth/me")
        .header(header::COOKIE, format!("hackathon_session={forged_token}"))
        .body(Body::empty())
        .unwrap();
    let (status, _, body) = common::send(app, req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        common::parse_json(&body)["error"]["code"],
        "UNAUTHENTICATED"
    );

    // Reverse-FK cleanup.
    sessions::Entity::delete_by_id(forged_session.id)
        .exec(&db)
        .await
        .unwrap();
    let _ = allowlist::Entity::find_by_id(victim.allowlist.id)
        .one(&db)
        .await
        .unwrap();
    attacker.cleanup(&db).await;
    victim.cleanup(&db).await;
}

#[tokio::test]
async fn sql_injection_payloads_in_auth_inputs_are_safely_rejected() {
    let (app, db, _) = build_app().await;
    let payloads = ["' OR '1'='1", "\"; DROP TABLE users; --"];

    for payload in payloads {
        let req = Request::builder()
            .uri("/api/v1/auth/me")
            .header(header::COOKIE, format!("hackathon_session={payload}"))
            .body(Body::empty())
            .unwrap();
        let (status, _, body) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert!(!body.to_lowercase().contains("sql"));
        assert!(!body.to_lowercase().contains("syntax"));

        let encoded = payload.replace(' ', "%20").replace('"', "%22");
        let req = Request::builder()
            .uri(format!(
                "/api/v1/auth/google/callback?code={encoded}&state={encoded}"
            ))
            .header(header::COOKIE, format!("oauth_bind={payload}"))
            .body(Body::empty())
            .unwrap();
        let (status, headers, _) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        assert_eq!(
            headers.get(header::LOCATION).unwrap().to_str().unwrap(),
            "http://localhost:5173/login?error=LOGIN_FAILED"
        );
    }

    // Repository parameterized query safety inside a rolled-back transaction.
    let txn = db.begin().await.unwrap();
    for payload in payloads {
        let found = auth_repo::find_user_by_email(&txn, payload).await.unwrap();
        assert!(found.is_none());
    }
    // Verify `users` table is intact and still queryable.
    let _ = users::Entity::find()
        .filter(users::Column::Email.eq("nonexistent-check@example.com"))
        .one(&txn)
        .await
        .unwrap();
    txn.rollback().await.unwrap();
}

#[tokio::test]
async fn validated_json_blocks_mass_assignment_privilege_escalation() {
    let app = Router::new().route("/profile", post(update_profile));

    for payload in [
        r#"{"displayName":"Alice","role":"ADMIN"}"#,
        r#"{"displayName":"Alice","isMainAdmin":true}"#,
    ] {
        let req = Request::builder()
            .method("POST")
            .uri("/profile")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(payload))
            .unwrap();
        let (status, _, body) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(common::parse_json(&body)["error"]["code"], "BAD_REQUEST");
    }
}

#[tokio::test]
async fn logout_and_logout_all_emit_cache_control_no_store() {
    let (app, db, _) = build_app().await;

    let fx1 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/logout")
        .header(
            header::COOKIE,
            format!("hackathon_session={}", fx1.session_token),
        )
        .header("origin", "http://localhost:5173")
        .header("x-csrf-token", &fx1.csrf_token)
        .body(Body::empty())
        .unwrap();
    let (status, headers, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
    fx1.cleanup(&db).await;

    let fx2 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/logout-all")
        .header(
            header::COOKIE,
            format!("hackathon_session={}", fx2.session_token),
        )
        .header("origin", "http://localhost:5173")
        .header("x-csrf-token", &fx2.csrf_token)
        .body(Body::empty())
        .unwrap();
    let (status, headers, _) = common::send(app, req).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
    fx2.cleanup(&db).await;
}
