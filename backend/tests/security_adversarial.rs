//! Dedicated adversarial security and vulnerability integration tests.

mod common;

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, HeaderValue, Request, StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::post;
use chrono::{Duration, Utc};
use project_submission::config::{AppEnv, Config};
use project_submission::errors::AppError;
use project_submission::middleware::auth::verify_csrf_and_origin;
use project_submission::middleware::extractors::ValidatedJson;
use project_submission::models::enums::PlatformRole;
use project_submission::models::{sessions, users};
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
fn config_debug_redacts_secrets() {
    let cfg = Config {
        app_env: AppEnv::Production,
        database_url: "postgres://user:super-secret-db-pass@localhost/db".to_string(),
        host: "127.0.0.1".to_string(),
        port: 3000,
        google_client_id: "public-client-id".to_string(),
        google_client_secret: "super-secret-oauth-value".to_string(),
        google_redirect_uri: "http://localhost:3000/callback".to_string(),
        frontend_origin: "http://localhost:5173".to_string(),
        oauth_pkce_key: "super-secret-pkce-key-0123456789abcdef".to_string(),
        cookie_secure: true,
        s3_endpoint: "https://account.r2.cloudflarestorage.com".to_string(),
        s3_region: "auto".to_string(),
        s3_bucket: "hackathon-media".to_string(),
        s3_access_key_id: "public-access-key".to_string(),
        s3_secret_access_key: "super-secret-r2-value".to_string(),
        s3_public_base_url: "https://media.example.com".to_string(),
        s3_force_path_style: false,
        media_images_webp_only: false,
        rate_limit_enabled: true,
        max_in_flight_requests: 256,
    };

    let dbg = format!("{cfg:?}");
    assert!(!dbg.contains("super-secret-db-pass"));
    assert!(!dbg.contains("super-secret-oauth-value"));
    assert!(!dbg.contains("super-secret-pkce-key"));
    assert!(!dbg.contains("super-secret-r2-value"));
    assert!(dbg.contains("[REDACTED]"));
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
async fn tower_http_emits_security_headers_and_request_id() {
    let (app, _, _) = build_app().await;
    let req = Request::builder().uri("/").body(Body::empty()).unwrap();
    let (status, headers, _) = common::send(app, req).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get("x-content-type-options").unwrap(), "nosniff");
    assert_eq!(headers.get("x-frame-options").unwrap(), "DENY");
    assert_eq!(headers.get("referrer-policy").unwrap(), "no-referrer");
    assert!(
        headers
            .get("x-request-id")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|s| !s.is_empty())
    );
}

#[tokio::test]
async fn cors_allows_trusted_origin_and_blocks_untrusted_origin() {
    let (app, _, _) = build_app().await;

    let req = Request::builder()
        .uri("/health")
        .header(header::ORIGIN, "http://localhost:5173")
        .body(Body::empty())
        .unwrap();
    let (status, headers, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers.get(header::ACCESS_CONTROL_ALLOW_ORIGIN).unwrap(),
        "http://localhost:5173"
    );
    assert_eq!(
        headers
            .get(header::ACCESS_CONTROL_ALLOW_CREDENTIALS)
            .unwrap(),
        "true"
    );

    let req = Request::builder()
        .uri("/health")
        .header(header::ORIGIN, "https://evil.example.com")
        .body(Body::empty())
        .unwrap();
    let (status, headers, _) = common::send(app, req).await;
    assert_eq!(status, StatusCode::OK);
    assert!(headers.get(header::ACCESS_CONTROL_ALLOW_ORIGIN).is_none());
}

#[tokio::test]
async fn body_limit_layer_rejects_oversized_payload_with_413() {
    let (_, _, state) = build_app().await;
    let app = project_submission::middleware::http::apply_http_layers(
        Router::new().route(
            "/echo-body",
            post(|_body: axum::body::Bytes| async { StatusCode::OK }),
        ),
        state,
    );
    let oversized = vec![b'a'; 1024 * 1024 + 64];

    let req = Request::builder()
        .method("POST")
        .uri("/echo-body")
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .body(Body::from(oversized))
        .unwrap();
    let (status, headers, body) = common::send(app, req).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(
        headers
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .contains("application/json")
    );
    let json = common::parse_json(&body);
    assert_eq!(json["error"]["code"], "PAYLOAD_TOO_LARGE");
    assert_eq!(
        json["error"]["requestId"],
        headers.get("x-request-id").unwrap().to_str().unwrap()
    );
}

#[tokio::test]
async fn streaming_oversized_json_into_validated_json_returns_413_envelope() {
    let (_, _, state) = build_app().await;
    let app = project_submission::middleware::http::apply_http_layers(
        Router::new().route("/profile", post(update_profile)),
        state,
    );

    let chunk = format!(r#"{{"displayName":"{}"}}"#, "x".repeat(1024 * 1024 + 128));
    let body = Body::from_stream(Body::from(chunk).into_data_stream());
    let req = Request::builder()
        .method("POST")
        .uri("/profile")
        .header(header::CONTENT_TYPE, "application/json")
        .body(body)
        .unwrap();
    let (status, headers, resp_body) = common::send(app, req).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(
        headers
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .contains("application/json")
    );
    let json = common::parse_json(&resp_body);
    assert_eq!(json["error"]["code"], "PAYLOAD_TOO_LARGE");
    assert_eq!(
        json["error"]["requestId"],
        headers.get("x-request-id").unwrap().to_str().unwrap()
    );
}

#[tokio::test]
async fn untrusted_request_id_is_sanitized_and_replaced() {
    let (app, _, _) = build_app().await;

    for bad_id in ["bad id with spaces", "a".repeat(65).as_str(), "inj/ection"] {
        let req = Request::builder()
            .uri("/nonexistent-route")
            .header("x-request-id", bad_id)
            .body(Body::empty())
            .unwrap();
        let (status, headers, body) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(
            headers
                .get(header::CONTENT_TYPE)
                .unwrap()
                .to_str()
                .unwrap()
                .contains("application/json")
        );
        let resp_id = headers.get("x-request-id").unwrap().to_str().unwrap();
        assert_ne!(resp_id, bad_id);
        assert!(Uuid::parse_str(resp_id).is_ok());
        let json = common::parse_json(&body);
        assert_eq!(json["error"]["code"], "NOT_FOUND");
        assert_eq!(json["error"]["requestId"], resp_id);
    }

    let req = Request::builder()
        .uri("/nonexistent-route")
        .header("x-request-id", "first-valid")
        .header("x-request-id", "second-valid")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(
        headers
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .contains("application/json")
    );
    let resp_id = headers.get("x-request-id").unwrap().to_str().unwrap();
    assert!(Uuid::parse_str(resp_id).is_ok());
    assert_eq!(common::parse_json(&body)["error"]["requestId"], resp_id);

    let req = Request::builder()
        .method("POST")
        .uri("/health")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = common::send(app, req).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert!(
        headers
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .contains("application/json")
    );
    assert_eq!(
        common::parse_json(&body)["error"]["code"],
        "METHOD_NOT_ALLOWED"
    );
}

#[tokio::test]
async fn callback_duplicate_query_params_redirect_safely_without_leaking_serde_error() {
    let (app, _, _) = build_app().await;
    let req = Request::builder()
        .uri("/api/v1/auth/google/callback?code=a&code=b&state=s")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = common::send(app, req).await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(
        headers.get(header::LOCATION).unwrap().to_str().unwrap(),
        "http://localhost:5173/login?error=LOGIN_FAILED"
    );
    assert!(body.is_empty());
}

#[tokio::test]
async fn cors_preflight_allows_trusted_and_rejects_untrusted_origin() {
    let (app, _, _) = build_app().await;

    let req = Request::builder()
        .method("OPTIONS")
        .uri("/api/v1/auth/logout")
        .header(header::ORIGIN, "http://localhost:5173")
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .header(header::ACCESS_CONTROL_REQUEST_HEADERS, "x-csrf-token")
        .body(Body::empty())
        .unwrap();
    let (_, headers, _) = common::send(app.clone(), req).await;
    assert_eq!(
        headers.get(header::ACCESS_CONTROL_ALLOW_ORIGIN).unwrap(),
        "http://localhost:5173"
    );

    let req = Request::builder()
        .method("OPTIONS")
        .uri("/api/v1/auth/logout")
        .header(header::ORIGIN, "https://evil.example.com")
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .body(Body::empty())
        .unwrap();
    let (_, headers, _) = common::send(app, req).await;
    assert!(headers.get(header::ACCESS_CONTROL_ALLOW_ORIGIN).is_none());
}

#[tokio::test]
async fn csrf_error_redacts_reason_in_production_and_explains_in_development() {
    let (db, _) = common::setup_test_db().await;
    let fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let cookie = format!("hackathon_session={}", fx.session_token);

    let prod_app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));
    let dev_app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Development),
    ));

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/logout")
        .header(header::COOKIE, &cookie)
        .header("x-csrf-token", &fx.csrf_token)
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = common::send(prod_app, req).await;
    let json = common::parse_json(&body);
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(json["error"]["code"], "CSRF_INVALID");
    assert_eq!(
        json["error"]["message"],
        "Request blocked by security policy"
    );
    assert_eq!(
        json["error"]["requestId"],
        headers.get("x-request-id").unwrap().to_str().unwrap()
    );

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/logout")
        .header(header::COOKIE, &cookie)
        .header("x-csrf-token", &fx.csrf_token)
        .body(Body::empty())
        .unwrap();
    let (status, _, body) = common::send(dev_app, req).await;
    let json = common::parse_json(&body);
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(json["error"]["code"], "CSRF_INVALID");
    assert_eq!(json["error"]["message"], "Missing Origin or Referer header");

    fx.cleanup(&db).await;
}

#[tokio::test]
async fn csrf_blocks_duplicate_origin_referer_and_csrf_header_smuggling() {
    let (_, _, state) = build_app().await;
    let csrf = "valid-csrf-token";
    let session = dummy_session(csrf);

    let mut dup_origin = HeaderMap::new();
    dup_origin.append("origin", HeaderValue::from_static("http://localhost:5173"));
    dup_origin.append("origin", HeaderValue::from_static("https://evil.example"));
    dup_origin.insert("x-csrf-token", HeaderValue::from_static(csrf));
    assert!(matches!(
        verify_csrf_and_origin(&dup_origin, &state, &session),
        Err(AppError::CsrfInvalid(_))
    ));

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

    let mut dup_csrf = HeaderMap::new();
    dup_csrf.insert("origin", HeaderValue::from_static("http://localhost:5173"));
    dup_csrf.append("x-csrf-token", HeaderValue::from_static(csrf));
    dup_csrf.append("x-csrf-token", HeaderValue::from_static("forged"));
    assert!(matches!(
        verify_csrf_and_origin(&dup_csrf, &state, &session),
        Err(AppError::CsrfInvalid(_))
    ));

    let mut bad_utf8 = HeaderMap::new();
    bad_utf8.insert("origin", HeaderValue::from_bytes(b"\xff\xfe").unwrap());
    bad_utf8.insert("x-csrf-token", HeaderValue::from_static(csrf));
    assert!(matches!(
        verify_csrf_and_origin(&bad_utf8, &state, &session),
        Err(AppError::CsrfInvalid(_))
    ));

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

    sessions::Entity::delete_by_id(forged_session.id)
        .exec(&db)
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

    let txn = db.begin().await.unwrap();
    for payload in payloads {
        let found = auth_repo::find_user_by_email(&txn, payload).await.unwrap();
        assert!(found.is_none());
    }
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

#[tokio::test]
async fn per_route_body_limits_and_callback_param_caps_are_enforced() {
    let (app, db, _) = build_app().await;

    // Body-less POST /api/v1/auth/logout and /logout-all enforce 4 KiB limit -> 413 JSON envelope.
    for uri in ["/api/v1/auth/logout", "/api/v1/auth/logout-all"] {
        let logout_payload = vec![b'x'; 4 * 1024 + 1];
        let req = Request::builder()
            .method("POST")
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::CONTENT_LENGTH, logout_payload.len())
            .body(Body::from(logout_payload))
            .unwrap();
        let (status, headers, body) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "uri={uri}");
        let json = common::parse_json(&body);
        assert_eq!(json["error"]["code"], "PAYLOAD_TOO_LARGE");
        assert_eq!(
            json["error"]["requestId"],
            headers.get("x-request-id").unwrap().to_str().unwrap()
        );
    }

    // Standard JSON admin writes enforce 64 KiB limit -> 413 JSON envelope.
    for uri in ["/api/v1/admin/sponsors", "/api/v1/admin/access"] {
        let payload = vec![b'a'; 64 * 1024 + 1];
        let req = Request::builder()
            .method("POST")
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::CONTENT_LENGTH, payload.len())
            .body(Body::from(payload))
            .unwrap();
        let (status, _, body) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "uri={uri}");
        assert_eq!(
            common::parse_json(&body)["error"]["code"],
            "PAYLOAD_TOO_LARGE"
        );
    }

    // Bulk import enforces 512 KiB limit -> 413 JSON envelope.
    let import_payload = vec![b'a'; 512 * 1024 + 1];
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/admin/access/import")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CONTENT_LENGTH, import_payload.len())
        .body(Body::from(import_payload))
        .unwrap();
    let (status, _, body) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(
        common::parse_json(&body)["error"]["code"],
        "PAYLOAD_TOO_LARGE"
    );

    // Regression check: after splitting /api/v1/media (52 MiB outer layer),
    // standard routes on create_router still reject > 1 MiB with 413.
    let over_1mib = vec![b'a'; 1024 * 1024 + 1];
    let req = Request::builder()
        .method("GET")
        .uri("/health")
        .header(header::CONTENT_LENGTH, over_1mib.len())
        .body(Body::from(over_1mib))
        .unwrap();
    let (status, _, body) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(
        common::parse_json(&body)["error"]["code"],
        "PAYLOAD_TOO_LARGE"
    );

    // Authenticated chunked/streaming bodies (no Content-Length) also return 413 JSON envelopes.
    let oc_fx = common::TestUserSession::create(&db, PlatformRole::Oc).await;
    for (uri, size) in [
        ("/api/v1/admin/access", 64 * 1024 + 1),
        ("/api/v1/admin/access/import", 512 * 1024 + 1),
    ] {
        let chunk = vec![b'z'; size];
        let stream_body = Body::from_stream(Body::from(chunk).into_data_stream());
        let req = Request::builder()
            .method("POST")
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .header(
                header::COOKIE,
                format!("hackathon_session={}", oc_fx.session_token),
            )
            .header("origin", "http://localhost:5173")
            .header("x-csrf-token", &oc_fx.csrf_token)
            .body(stream_body)
            .unwrap();
        let (status, _, body) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "streaming uri={uri}");
        assert_eq!(
            common::parse_json(&body)["error"]["code"],
            "PAYLOAD_TOO_LARGE"
        );
    }
    oc_fx.cleanup(&db).await;

    // Oversized code or state on OAuth callback redirects safely to LOGIN_FAILED.
    let long_code = "c".repeat(2049);
    let long_state = "s".repeat(513);
    for query in [
        format!("code={long_code}&state=ok"),
        format!("code=ok&state={long_state}"),
    ] {
        let req = Request::builder()
            .uri(format!("/api/v1/auth/google/callback?{query}"))
            .body(Body::empty())
            .unwrap();
        let (status, headers, _) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::SEE_OTHER);
        assert_eq!(
            headers.get(header::LOCATION).unwrap().to_str().unwrap(),
            "http://localhost:5173/login?error=LOGIN_FAILED"
        );
    }
}
