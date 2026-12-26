//! Full-router HTTP integration tests against `project_submission::routes::create_router`.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::{Duration, Utc};
use project_submission::models::enums::PlatformRole;
use project_submission::models::{allowlist, sessions, users};
use project_submission::routes::create_router;
use project_submission::state::AppState;
use sea_orm::{ActiveModelTrait, Set};

async fn build_app() -> (axum::Router, sea_orm::DatabaseConnection) {
    let (db, config) = common::setup_test_db().await;
    let state = AppState::new(db.clone(), config);
    (create_router(state), db)
}

#[tokio::test]
async fn root_and_health_endpoints_work_at_top_level_and_v1() {
    let (app, _) = build_app().await;

    for path in ["/", "/api/v1"] {
        let req = Request::builder().uri(path).body(Body::empty()).unwrap();
        let (status, _, body) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::OK, "path {path}");
        assert_eq!(body, "Root Handler");
    }

    for path in ["/health", "/api/v1/health"] {
        let req = Request::builder().uri(path).body(Body::empty()).unwrap();
        let (status, _, body) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::OK, "path {path}");
        let json = common::parse_json(&body);
        assert_eq!(json["status"], "ok");
        assert_eq!(json["database"], "connected");
    }
}

#[tokio::test]
async fn auth_me_validates_session_user_and_allowlist_state() {
    let (app, db) = build_app().await;

    // Missing cookie -> 401.
    let req = Request::builder()
        .uri("/api/v1/auth/me")
        .body(Body::empty())
        .unwrap();
    let (status, _, body) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        common::parse_json(&body)["error"]["code"],
        "UNAUTHENTICATED"
    );

    // Unknown cookie -> 401.
    let req = Request::builder()
        .uri("/api/v1/auth/me")
        .header(header::COOKIE, "hackathon_session=does-not-exist")
        .body(Body::empty())
        .unwrap();
    let (status, _, body) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        common::parse_json(&body)["error"]["code"],
        "UNAUTHENTICATED"
    );

    // Valid session -> 200 with Cache-Control: no-store and exact payload.
    let fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let cookie = format!("hackathon_session={}", fx.session_token);
    let req = Request::builder()
        .uri("/api/v1/auth/me")
        .header(header::COOKIE, &cookie)
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
    let json = common::parse_json(&body);
    assert_eq!(json["user"]["id"], fx.user.id.to_string());
    assert_eq!(json["user"]["email"], fx.user.email);
    assert_eq!(json["user"]["displayName"], "Test Builder");
    assert_eq!(json["user"]["avatarUrl"], "https://example.com/pfp.png");
    assert_eq!(json["role"], "PARTICIPANT");

    // Disabled user -> 401.
    let now = Utc::now().fixed_offset();
    let mut u: users::ActiveModel = fx.user.clone().into();
    u.disabled_at = Set(Some(now));
    let u = u.update(&db).await.unwrap();
    let req = Request::builder()
        .uri("/api/v1/auth/me")
        .header(header::COOKIE, &cookie)
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Re-enable user, revoke allowlist -> 401.
    let mut u: users::ActiveModel = u.into();
    u.disabled_at = Set(None);
    u.update(&db).await.unwrap();
    let mut a: allowlist::ActiveModel = fx.allowlist.clone().into();
    a.revoked_at = Set(Some(now));
    let a = a.update(&db).await.unwrap();
    let req = Request::builder()
        .uri("/api/v1/auth/me")
        .header(header::COOKIE, &cookie)
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Restore allowlist, expire session -> 401.
    let mut a: allowlist::ActiveModel = a.into();
    a.revoked_at = Set(None);
    a.update(&db).await.unwrap();
    let mut s: sessions::ActiveModel = fx.session.clone().into();
    s.expires_at = Set(now - Duration::minutes(5));
    s.update(&db).await.unwrap();
    let req = Request::builder()
        .uri("/api/v1/auth/me")
        .header(header::COOKIE, &cookie)
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = common::send(app, req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    fx.cleanup(&db).await;
}

#[tokio::test]
async fn csrf_endpoint_rotates_token_and_invalidates_old_token() {
    let (app, db) = build_app().await;

    // Unauthenticated -> 401.
    let req = Request::builder()
        .uri("/api/v1/auth/csrf")
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let fx = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let cookie = format!("hackathon_session={}", fx.session_token);
    let old_csrf = fx.csrf_token.clone();

    let req = Request::builder()
        .uri("/api/v1/auth/csrf")
        .header(header::COOKIE, &cookie)
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
    let new_csrf = common::parse_json(&body)["csrfToken"]
        .as_str()
        .unwrap()
        .to_string();
    assert_ne!(new_csrf, old_csrf);

    // Old CSRF token must fail logout.
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/logout")
        .header(header::COOKIE, &cookie)
        .header("origin", "http://localhost:5173")
        .header("x-csrf-token", &old_csrf)
        .body(Body::empty())
        .unwrap();
    let (status, _, body) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(common::parse_json(&body)["error"]["code"], "CSRF_INVALID");

    // Rotated CSRF token succeeds.
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/logout")
        .header(header::COOKIE, &cookie)
        .header("origin", "http://localhost:5173")
        .header("x-csrf-token", &new_csrf)
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = common::send(app, req).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    fx.cleanup(&db).await;
}

#[tokio::test]
async fn logout_enforces_csrf_origin_and_revokes_session() {
    let (app, db) = build_app().await;

    // Unauthenticated -> 401.
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/logout")
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let fx = common::TestUserSession::create(&db, PlatformRole::Oc).await;
    let cookie = format!("hackathon_session={}", fx.session_token);

    // Missing Origin -> 403 CSRF_INVALID.
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/logout")
        .header(header::COOKIE, &cookie)
        .header("x-csrf-token", &fx.csrf_token)
        .body(Body::empty())
        .unwrap();
    let (status, _, body) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(common::parse_json(&body)["error"]["code"], "CSRF_INVALID");

    // Spoofed prefix Origin -> 403 CSRF_INVALID.
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/logout")
        .header(header::COOKIE, &cookie)
        .header("origin", "http://localhost:5173.evil.com")
        .header("x-csrf-token", &fx.csrf_token)
        .body(Body::empty())
        .unwrap();
    let (status, _, body) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(common::parse_json(&body)["error"]["code"], "CSRF_INVALID");

    // Wrong CSRF token -> 403 CSRF_INVALID.
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/logout")
        .header(header::COOKIE, &cookie)
        .header("origin", "http://localhost:5173")
        .header("x-csrf-token", "wrong-token")
        .body(Body::empty())
        .unwrap();
    let (status, _, body) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(common::parse_json(&body)["error"]["code"], "CSRF_INVALID");

    // Valid logout -> 204 and clears cookie.
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/logout")
        .header(header::COOKIE, &cookie)
        .header("origin", "http://localhost:5173")
        .header("x-csrf-token", &fx.csrf_token)
        .body(Body::empty())
        .unwrap();
    let (status, headers, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let set_cookie = headers
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(set_cookie.contains("hackathon_session="));
    assert!(set_cookie.contains("Max-Age=0"));

    // Subsequent /me returns 401.
    let req = Request::builder()
        .uri("/api/v1/auth/me")
        .header(header::COOKIE, &cookie)
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = common::send(app, req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    fx.cleanup(&db).await;
}

#[tokio::test]
async fn logout_all_revokes_all_sessions_for_user() {
    let (app, db) = build_app().await;
    let fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let (second_token, _) = fx.add_session(&db).await;

    let cookie1 = format!("hackathon_session={}", fx.session_token);
    let cookie2 = format!("hackathon_session={second_token}");

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/logout-all")
        .header(header::COOKIE, &cookie1)
        .header("origin", "http://localhost:5173")
        .header("x-csrf-token", &fx.csrf_token)
        .body(Body::empty())
        .unwrap();
    let (status, headers, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let set_cookie = headers
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(set_cookie.contains("Max-Age=0"));

    // Both sessions must now be invalid.
    for cookie in [&cookie1, &cookie2] {
        let req = Request::builder()
            .uri("/api/v1/auth/me")
            .header(header::COOKIE, cookie)
            .body(Body::empty())
            .unwrap();
        let (status, _, _) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    fx.cleanup(&db).await;
}

#[tokio::test]
async fn google_start_returns_503_when_oauth_not_configured() {
    let (app, _) = build_app().await;
    let req = Request::builder()
        .uri("/api/v1/auth/google/start")
        .body(Body::empty())
        .unwrap();
    let (status, _, body) = common::send(app, req).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        common::parse_json(&body)["error"]["code"],
        "SERVICE_UNAVAILABLE"
    );
}

#[tokio::test]
async fn google_callback_redirects_on_error_and_missing_or_invalid_state() {
    let (app, _) = build_app().await;

    let cases = vec![
        (
            "/api/v1/auth/google/callback?error=access_denied",
            None,
            "http://localhost:5173/login?error=ACCESS_DENIED",
        ),
        (
            "/api/v1/auth/google/callback",
            None,
            "http://localhost:5173/login?error=LOGIN_FAILED",
        ),
        (
            "/api/v1/auth/google/callback?code=abc&state=xyz",
            None,
            "http://localhost:5173/login?error=LOGIN_FAILED",
        ),
        (
            "/api/v1/auth/google/callback?code=abc&state=unknown-state",
            Some("oauth_bind=unknown-binding"),
            "http://localhost:5173/login?error=LOGIN_FAILED",
        ),
    ];

    for (uri, cookie, expected_location) in cases {
        let mut builder = Request::builder().uri(uri);
        if let Some(c) = cookie {
            builder = builder.header(header::COOKIE, c);
        }
        let req = builder.body(Body::empty()).unwrap();
        let (status, headers, _) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::SEE_OTHER, "uri {uri}");
        assert_eq!(
            headers.get(header::LOCATION).unwrap().to_str().unwrap(),
            expected_location,
            "uri {uri}"
        );
        assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
        let set_cookie = headers
            .get(header::SET_COOKIE)
            .unwrap()
            .to_str()
            .unwrap()
            .to_string();
        assert!(set_cookie.contains("oauth_bind="));
        assert!(set_cookie.contains("Max-Age=0"));
    }
}
