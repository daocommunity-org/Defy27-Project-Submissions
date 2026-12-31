//! Integration & adversarial tests for venue-safe in-memory rate limiting and `503` load shedding.

mod common;

use std::collections::HashMap;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use common::{TestUserSession, parse_json, send, setup_test_db, test_config_with_env};
use project_submission::config::AppEnv;
use project_submission::models::enums::PlatformRole;
use project_submission::routes::create_router;
use project_submission::state::AppState;
use project_submission::utils::auth::cookies::session_cookie_name;
use project_submission::utils::rate_limit::{RateLimitPolicy, RateLimitTier, RateLimiter};
use tokio::time::sleep;

fn cookie_header(token: &str) -> String {
    format!("{}={token}", session_cookie_name(false))
}

#[tokio::test]
async fn per_user_isolation_protects_venue_wifi_and_sets_headers() {
    let (db, _) = setup_test_db().await;
    let user_a = TestUserSession::create(&db, PlatformRole::Participant).await;
    let user_b = TestUserSession::create(&db, PlatformRole::Participant).await;

    let mut overrides = HashMap::new();
    overrides.insert(
        RateLimitTier::AuthRead,
        RateLimitPolicy {
            burst: 3,
            refill_per_sec: 0.01,
        },
    );
    let state = AppState::new(db.clone(), test_config_with_env(AppEnv::Production))
        .with_rate_limiter(RateLimiter::with_overrides(true, overrides));
    let app = create_router(state);

    for expected_remaining in ["2", "1", "0"] {
        let req = Request::builder()
            .method(Method::GET)
            .uri("/api/v1/auth/me")
            .header(header::COOKIE, cookie_header(&user_a.session_token))
            .body(Body::empty())
            .unwrap();
        let (status, headers, _) = send(app.clone(), req).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers.get("x-ratelimit-limit").unwrap(), "3");
        assert_eq!(
            headers.get("x-ratelimit-remaining").unwrap(),
            expected_remaining
        );
        assert!(headers.get("x-ratelimit-reset").is_some());
    }

    // 4th request for User A is rate-limited with safe production message & Retry-After.
    let blocked_req = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/auth/me")
        .header(header::COOKIE, cookie_header(&user_a.session_token))
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = send(app.clone(), blocked_req).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    let retry_after: u64 = headers
        .get(header::RETRY_AFTER)
        .unwrap()
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!(retry_after >= 1);
    let json = parse_json(&body);
    assert_eq!(json["error"]["code"], "RATE_LIMITED");
    assert_eq!(
        json["error"]["message"],
        "Too many requests; please try again later"
    );
    assert!(json["error"]["requestId"].is_string());

    // User B on the exact same app instance is unaffected (no IP blocking).
    let b_req = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/auth/me")
        .header(header::COOKIE, cookie_header(&user_b.session_token))
        .body(Body::empty())
        .unwrap();
    let (b_status, b_headers, _) = send(app, b_req).await;
    assert_eq!(b_status, StatusCode::OK);
    assert_eq!(b_headers.get("x-ratelimit-remaining").unwrap(), "2");

    user_a.cleanup(&db).await;
    user_b.cleanup(&db).await;
}

#[tokio::test]
async fn token_bucket_refills_and_recovers_after_burst() {
    let (db, _) = setup_test_db().await;
    let user = TestUserSession::create(&db, PlatformRole::Participant).await;

    let mut overrides = HashMap::new();
    overrides.insert(
        RateLimitTier::AuthRead,
        RateLimitPolicy {
            burst: 2,
            refill_per_sec: 2.0,
        },
    );
    let state = AppState::new(db.clone(), test_config_with_env(AppEnv::Development))
        .with_rate_limiter(RateLimiter::with_overrides(true, overrides));
    let app = create_router(state);

    for _ in 0..2 {
        let req = Request::builder()
            .method(Method::GET)
            .uri("/api/v1/auth/me")
            .header(header::COOKIE, cookie_header(&user.session_token))
            .body(Body::empty())
            .unwrap();
        let (status, _, _) = send(app.clone(), req).await;
        assert_eq!(status, StatusCode::OK);
    }

    let req3 = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/auth/me")
        .header(header::COOKIE, cookie_header(&user.session_token))
        .body(Body::empty())
        .unwrap();
    let (status3, _, body3) = send(app.clone(), req3).await;
    assert_eq!(status3, StatusCode::TOO_MANY_REQUESTS);
    // Development mode exposes diagnostic tier hint.
    let json3 = parse_json(&body3);
    assert!(
        json3["error"]["message"]
            .as_str()
            .unwrap()
            .contains("AuthRead")
    );

    sleep(Duration::from_millis(600)).await;

    let req4 = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/auth/me")
        .header(header::COOKIE, cookie_header(&user.session_token))
        .body(Body::empty())
        .unwrap();
    let (status4, _, _) = send(app, req4).await;
    assert_eq!(status4, StatusCode::OK);

    user.cleanup(&db).await;
}

#[tokio::test]
async fn concurrent_burst_never_exceeds_token_bucket_capacity() {
    let (db, _) = setup_test_db().await;
    let user = TestUserSession::create(&db, PlatformRole::Participant).await;

    let mut overrides = HashMap::new();
    overrides.insert(
        RateLimitTier::AuthRead,
        RateLimitPolicy {
            burst: 4,
            refill_per_sec: 0.001,
        },
    );
    let state = AppState::new(db.clone(), test_config_with_env(AppEnv::Production))
        .with_rate_limiter(RateLimiter::with_overrides(true, overrides));
    let app = create_router(state);

    let mut handles = Vec::new();
    for _ in 0..12 {
        let app_clone = app.clone();
        let token = user.session_token.clone();
        handles.push(tokio::spawn(async move {
            let req = Request::builder()
                .method(Method::GET)
                .uri("/api/v1/auth/me")
                .header(header::COOKIE, cookie_header(&token))
                .body(Body::empty())
                .unwrap();
            let (status, _, _) = send(app_clone, req).await;
            status
        }));
    }

    let mut ok_count = 0usize;
    let mut limited_count = 0usize;
    for handle in handles {
        match handle.await.unwrap() {
            StatusCode::OK => ok_count += 1,
            StatusCode::TOO_MANY_REQUESTS => limited_count += 1,
            other => panic!("unexpected status: {other}"),
        }
    }

    assert_eq!(ok_count, 4);
    assert_eq!(limited_count, 8);

    user.cleanup(&db).await;
}

#[tokio::test]
async fn csrf_rejection_runs_before_user_write_rate_limit() {
    let (db, _) = setup_test_db().await;
    let user = TestUserSession::create(&db, PlatformRole::Participant).await;

    let mut overrides = HashMap::new();
    overrides.insert(
        RateLimitTier::AuthWrite,
        RateLimitPolicy {
            burst: 1,
            refill_per_sec: 0.001,
        },
    );
    let state = AppState::new(db.clone(), test_config_with_env(AppEnv::Production))
        .with_rate_limiter(RateLimiter::with_overrides(true, overrides));
    let app = create_router(state);

    // 5 forged requests without X-CSRF-Token must return 403 and NOT drain the user's bucket.
    for _ in 0..5 {
        let forged = Request::builder()
            .method(Method::POST)
            .uri("/api/v1/auth/logout")
            .header(header::COOKIE, cookie_header(&user.session_token))
            .header(header::ORIGIN, "http://localhost:5173")
            .body(Body::empty())
            .unwrap();
        let (status, _, body) = send(app.clone(), forged).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(parse_json(&body)["error"]["code"], "CSRF_INVALID");
    }

    // Legitimate logout still has its 1 token available and succeeds (204).
    let valid = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/auth/logout")
        .header(header::COOKIE, cookie_header(&user.session_token))
        .header(header::ORIGIN, "http://localhost:5173")
        .header("x-csrf-token", &user.csrf_token)
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = send(app, valid).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    user.cleanup(&db).await;
}

#[tokio::test]
async fn global_circuit_breaker_limits_public_routes_but_never_health() {
    let (db, _) = setup_test_db().await;

    let mut overrides = HashMap::new();
    overrides.insert(
        RateLimitTier::PublicGlobal,
        RateLimitPolicy {
            burst: 2,
            refill_per_sec: 0.001,
        },
    );
    let state = AppState::new(db, test_config_with_env(AppEnv::Production))
        .with_rate_limiter(RateLimiter::with_overrides(true, overrides));
    let app = create_router(state);

    // /api/v1/event returns 200 or 404 (if unconfigured) for the first 2 requests, then 429 on 3rd.
    for _ in 0..2 {
        let req = Request::builder()
            .method(Method::GET)
            .uri("/api/v1/event")
            .body(Body::empty())
            .unwrap();
        let (status, _, _) = send(app.clone(), req).await;
        assert_ne!(status, StatusCode::TOO_MANY_REQUESTS);
    }

    let req3 = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/event")
        .body(Body::empty())
        .unwrap();
    let (status3, headers3, body3) = send(app.clone(), req3).await;
    assert_eq!(status3, StatusCode::TOO_MANY_REQUESTS);
    assert!(headers3.get(header::RETRY_AFTER).is_some());
    assert_eq!(parse_json(&body3)["error"]["code"], "RATE_LIMITED");

    // Health endpoints are never rate-limited.
    for uri in ["/health", "/api/v1/health"] {
        let req = Request::builder()
            .method(Method::GET)
            .uri(uri)
            .body(Body::empty())
            .unwrap();
        let (status, _, _) = send(app.clone(), req).await;
        assert_eq!(status, StatusCode::OK);
    }
}

#[tokio::test]
async fn rate_limit_disabled_bypasses_all_checks() {
    let (db, _) = setup_test_db().await;
    let user = TestUserSession::create(&db, PlatformRole::Participant).await;

    let mut overrides = HashMap::new();
    overrides.insert(
        RateLimitTier::AuthRead,
        RateLimitPolicy {
            burst: 1,
            refill_per_sec: 0.001,
        },
    );
    let state = AppState::new(db.clone(), test_config_with_env(AppEnv::Production))
        .with_rate_limiter(RateLimiter::with_overrides(false, overrides));
    let app = create_router(state);

    for _ in 0..10 {
        let req = Request::builder()
            .method(Method::GET)
            .uri("/api/v1/auth/me")
            .header(header::COOKIE, cookie_header(&user.session_token))
            .body(Body::empty())
            .unwrap();
        let (status, _, _) = send(app.clone(), req).await;
        assert_eq!(status, StatusCode::OK);
    }

    user.cleanup(&db).await;
}

#[tokio::test]
async fn load_shedding_returns_503_with_retry_after_and_skips_health_and_exposes_cors_headers() {
    let (db, _) = setup_test_db().await;

    let state = AppState::new(db, test_config_with_env(AppEnv::Production)).with_max_in_flight(0);
    let app = create_router(state);

    // Non-health request sheds immediately with 503 + ErrorEnvelope + Retry-After: 1 + CORS expose headers.
    let req = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/tracks")
        .header(header::ORIGIN, "http://localhost:5173")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = send(app.clone(), req).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(headers.get(header::RETRY_AFTER).unwrap(), "1");
    assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
    let expose = headers
        .get(header::ACCESS_CONTROL_EXPOSE_HEADERS)
        .unwrap()
        .to_str()
        .unwrap()
        .to_ascii_lowercase();
    for expected in [
        "retry-after",
        "x-ratelimit-limit",
        "x-ratelimit-remaining",
        "x-ratelimit-reset",
        "content-disposition",
        "x-export-truncated",
    ] {
        assert!(
            expose.contains(expected),
            "missing exposed header {expected} in {expose}"
        );
    }
    let json = parse_json(&body);
    assert_eq!(json["error"]["code"], "SERVICE_UNAVAILABLE");
    assert_eq!(json["error"]["message"], "Service temporarily unavailable");
    assert!(json["error"]["requestId"].is_string());

    // Health probes remain 200 OK even when saturated (GET/HEAD only; POST /health is shed).
    for uri in ["/health", "/api/v1/health"] {
        let req = Request::builder()
            .method(Method::GET)
            .uri(uri)
            .body(Body::empty())
            .unwrap();
        let (status, _, _) = send(app.clone(), req).await;
        assert_eq!(status, StatusCode::OK);
    }

    let post_health = Request::builder()
        .method(Method::POST)
        .uri("/health")
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = send(app, post_health).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn load_shed_semaphore_releases_permit_after_request() {
    let (db, _) = setup_test_db().await;
    let state = AppState::new(db, test_config_with_env(AppEnv::Production)).with_max_in_flight(1);
    let held_permit = state
        .in_flight_semaphore
        .clone()
        .try_acquire_owned()
        .expect("single permit should be available");
    let app = create_router(state);

    // Saturated while permit is held -> 503.
    let req1 = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/tracks")
        .body(Body::empty())
        .unwrap();
    let (status1, _, _) = send(app.clone(), req1).await;
    assert_eq!(status1, StatusCode::SERVICE_UNAVAILABLE);

    // Once released, requests succeed normally again.
    drop(held_permit);
    let req2 = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/tracks")
        .body(Body::empty())
        .unwrap();
    let (status2, _, _) = send(app, req2).await;
    assert_eq!(status2, StatusCode::OK);
}

#[tokio::test]
async fn oauth_start_flood_does_not_block_oauth_callback() {
    let (db, _) = setup_test_db().await;

    let mut overrides = HashMap::new();
    overrides.insert(
        RateLimitTier::OAuthStartGlobal,
        RateLimitPolicy {
            burst: 1,
            refill_per_sec: 0.001,
        },
    );
    overrides.insert(
        RateLimitTier::OAuthCallbackGlobal,
        RateLimitPolicy {
            burst: 2,
            refill_per_sec: 0.001,
        },
    );
    let state = AppState::new(db, test_config_with_env(AppEnv::Production))
        .with_rate_limiter(RateLimiter::with_overrides(true, overrides));
    let app = create_router(state);

    // First start allowed (503 unconfigured OAuth, not 429), second start rate-limited.
    let s1 = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/auth/google/start")
        .body(Body::empty())
        .unwrap();
    assert_ne!(send(app.clone(), s1).await.0, StatusCode::TOO_MANY_REQUESTS);

    let s2 = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/auth/google/start")
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(app.clone(), s2).await.0, StatusCode::TOO_MANY_REQUESTS);

    // Callback uses its own isolated bucket and is NOT blocked by the start flood.
    let cb = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/auth/google/callback?code=fake&state=fake")
        .body(Body::empty())
        .unwrap();
    assert_ne!(send(app, cb).await.0, StatusCode::TOO_MANY_REQUESTS);
}

#[test]
#[should_panic(expected = "invalid refill_per_sec")]
fn rate_limiter_rejects_nan_refill_rate() {
    let mut overrides = HashMap::new();
    overrides.insert(
        RateLimitTier::AuthRead,
        RateLimitPolicy {
            burst: 1,
            refill_per_sec: f64::NAN,
        },
    );
    let _ = RateLimiter::with_overrides(true, overrides);
}

#[tokio::test]
async fn team_join_csv_export_and_unauth_401_wiring() {
    let (db, _) = setup_test_db().await;
    let participant = TestUserSession::create(&db, PlatformRole::Participant).await;
    let sponsor = TestUserSession::create(&db, PlatformRole::Sponsor).await;

    let mut overrides = HashMap::new();
    overrides.insert(
        RateLimitTier::TeamJoin,
        RateLimitPolicy {
            burst: 1,
            refill_per_sec: 0.001,
        },
    );
    overrides.insert(
        RateLimitTier::CsvExport,
        RateLimitPolicy {
            burst: 1,
            refill_per_sec: 0.001,
        },
    );
    let state = AppState::new(db.clone(), test_config_with_env(AppEnv::Production))
        .with_rate_limiter(RateLimiter::with_overrides(true, overrides));
    let app = create_router(state);

    // Unauthenticated requests get 401 and never consume a user's bucket.
    let unauth = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/sponsor/projects/export")
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(app.clone(), unauth).await.0, StatusCode::UNAUTHORIZED);

    // Sponsor CSV export allows 1, then returns 429 on 2nd.
    let exp1 = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/sponsor/projects/export")
        .header(header::COOKIE, cookie_header(&sponsor.session_token))
        .body(Body::empty())
        .unwrap();
    assert_eq!(send(app.clone(), exp1).await.0, StatusCode::OK);

    let exp2 = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/sponsor/projects/export")
        .header(header::COOKIE, cookie_header(&sponsor.session_token))
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        send(app.clone(), exp2).await.0,
        StatusCode::TOO_MANY_REQUESTS
    );

    // Team join uses its own TeamJoin bucket (1st hits validation/event/404, 2nd returns 429).
    let join1 = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/teams/join")
        .header(header::COOKIE, cookie_header(&participant.session_token))
        .header(header::ORIGIN, "http://localhost:5173")
        .header("x-csrf-token", &participant.csrf_token)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"joinCode":"ABCDEF"}"#))
        .unwrap();
    assert_ne!(
        send(app.clone(), join1).await.0,
        StatusCode::TOO_MANY_REQUESTS
    );

    let join2 = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/teams/join")
        .header(header::COOKIE, cookie_header(&participant.session_token))
        .header(header::ORIGIN, "http://localhost:5173")
        .header("x-csrf-token", &participant.csrf_token)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"joinCode":"ABCDEF"}"#))
        .unwrap();
    assert_eq!(send(app, join2).await.0, StatusCode::TOO_MANY_REQUESTS);

    participant.cleanup(&db).await;
    sponsor.cleanup(&db).await;
}
