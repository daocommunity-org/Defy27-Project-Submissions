//! Integration, concurrency, and security tests for User Profiles (`/api/v1/users`).

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::Utc;
use project_submission::config::AppEnv;
use project_submission::models::enums::PlatformRole;
use project_submission::models::{allowlist, audit_logs, users};
use project_submission::routes::create_router;
use project_submission::state::AppState;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use serde_json::{Value, json};
use uuid::Uuid;

fn authed_get(uri: &str, session_token: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .header(header::COOKIE, format!("hackathon_session={session_token}"))
        .body(Body::empty())
        .unwrap()
}

fn authed_patch(uri: &str, session_token: &str, csrf_token: &str, body: Value) -> Request<Body> {
    let bytes = serde_json::to_vec(&body).unwrap();
    Request::builder()
        .method("PATCH")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CONTENT_LENGTH, bytes.len())
        .header(header::COOKIE, format!("hackathon_session={session_token}"))
        .header("origin", "http://localhost:5173")
        .header("x-csrf-token", csrf_token)
        .body(Body::from(bytes))
        .unwrap()
}

fn public_get(uri: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .body(Body::empty())
        .unwrap()
}

async fn cleanup_user_audits(db: &DatabaseConnection, user_ids: &[Uuid]) {
    if user_ids.is_empty() {
        return;
    }
    audit_logs::Entity::delete_many()
        .filter(audit_logs::Column::TargetId.is_in(user_ids.iter().copied()))
        .exec(db)
        .await
        .unwrap();
}

#[tokio::test]
async fn users_profile_all_roles_get_me_patch_me_and_public_view() {
    let (db, config) = common::setup_test_db().await;
    let admin_fx = common::TestAdminSession::create(&db, &config.database_url).await;
    let oc_fx = common::TestUserSession::create(&db, PlatformRole::Oc).await;
    let sponsor_fx = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let participant_fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));

    let sponsor_id = sponsor_fx.allowlist.sponsor_id.expect("sponsor has org id");

    let cases = [
        (
            "ADMIN",
            admin_fx.user.id,
            &admin_fx.user.email,
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            false,
        ),
        (
            "OC",
            oc_fx.user.id,
            &oc_fx.user.email,
            &oc_fx.session_token,
            &oc_fx.csrf_token,
            false,
        ),
        (
            "SPONSOR",
            sponsor_fx.user.id,
            &sponsor_fx.user.email,
            &sponsor_fx.session_token,
            &sponsor_fx.csrf_token,
            true,
        ),
        (
            "PARTICIPANT",
            participant_fx.user.id,
            &participant_fx.user.email,
            &participant_fx.session_token,
            &participant_fx.csrf_token,
            false,
        ),
    ];

    for (expected_role, user_id, email, session_token, csrf_token, expect_sponsor) in cases {
        // 1. GET /api/v1/users/me returns own profile + role + optional sponsor org.
        let (status, headers, body) =
            common::send(app.clone(), authed_get("/api/v1/users/me", session_token)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            headers
                .get(header::CACHE_CONTROL)
                .and_then(|v| v.to_str().ok()),
            Some("no-store")
        );
        let me = common::parse_json(&body);
        assert_eq!(me["id"], user_id.to_string());
        assert_eq!(me["email"], email.as_str());
        assert_eq!(me["role"], expected_role);
        assert!(me["createdAt"].is_string());
        assert!(me["updatedAt"].is_string());
        if expect_sponsor {
            assert_eq!(me["sponsor"]["id"], sponsor_id.to_string());
            assert!(me["sponsor"]["name"].is_string());
        } else {
            assert!(me.get("sponsor").is_none());
        }

        // 2. PATCH /api/v1/users/me updates fields with trimming and writes audit log.
        let new_name = format!("  {expected_role} Updated  ");
        let (status, headers, body) = common::send(
            app.clone(),
            authed_patch(
                "/api/v1/users/me",
                session_token,
                csrf_token,
                json!({
                    "displayName": new_name,
                    "avatarUrl": "  https://example.com/avatar.png  ",
                    "githubUrl": "https://github.com/defy27",
                    "linkedinUrl": "https://www.linkedin.com/in/defy27"
                }),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            headers
                .get(header::CACHE_CONTROL)
                .and_then(|v| v.to_str().ok()),
            Some("no-store")
        );
        let updated = common::parse_json(&body);
        assert_eq!(updated["displayName"], format!("{expected_role} Updated"));
        assert_eq!(updated["avatarUrl"], "https://example.com/avatar.png");
        assert_eq!(updated["githubUrl"], "https://github.com/defy27");
        assert_eq!(updated["linkedinUrl"], "https://www.linkedin.com/in/defy27");
        assert_eq!(updated["role"], expected_role);

        let user_row = users::Entity::find_by_id(user_id)
            .one(&db)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(user_row.updated_by, Some(user_id));

        let audits = audit_logs::Entity::find()
            .filter(audit_logs::Column::TargetId.eq(user_id))
            .filter(audit_logs::Column::Action.eq("USER_PROFILE_UPDATED"))
            .all(&db)
            .await
            .unwrap();
        assert_eq!(audits.len(), 1);
        assert_eq!(audits[0].actor_id, Some(user_id));
        assert_eq!(audits[0].target_type, "users");
        let changed = audits[0].metadata["changedFields"].as_array().unwrap();
        assert_eq!(changed.len(), 4);

        // 3. Public GET /api/v1/users/{user_id} exposes role/sponsor/links without email.
        let (status, headers, body) =
            common::send(app.clone(), public_get(&format!("/api/v1/users/{user_id}"))).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            headers
                .get(header::CACHE_CONTROL)
                .and_then(|v| v.to_str().ok()),
            Some("no-store")
        );
        let public = common::parse_json(&body);
        assert_eq!(public["id"], user_id.to_string());
        assert_eq!(public["displayName"], format!("{expected_role} Updated"));
        assert_eq!(public["avatarUrl"], "https://example.com/avatar.png");
        assert_eq!(public["githubUrl"], "https://github.com/defy27");
        assert_eq!(public["linkedinUrl"], "https://www.linkedin.com/in/defy27");
        assert_eq!(public["role"], expected_role);
        assert!(
            public.get("email").is_none(),
            "public profile must omit email"
        );
        assert!(public.get("disabledAt").is_none());
        assert!(public.get("createdBy").is_none());
        assert!(public.get("updatedBy").is_none());
        if expect_sponsor {
            assert_eq!(public["sponsor"]["id"], sponsor_id.to_string());
            assert!(public["sponsor"].get("createdAt").is_none());
            assert!(public["sponsor"].get("createdBy").is_none());
            assert!(public["sponsor"].get("updatedAt").is_none());
            assert!(public["sponsor"].get("updatedBy").is_none());
        } else {
            assert!(public.get("sponsor").is_none());
        }
    }

    // 4. Clearing nullable URLs with explicit null and blank string works cleanly.
    let (status, _, body) = common::send(
        app,
        authed_patch(
            "/api/v1/users/me",
            &participant_fx.session_token,
            &participant_fx.csrf_token,
            json!({
                "avatarUrl": null,
                "githubUrl": "   "
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let cleared = common::parse_json(&body);
    assert!(cleared["avatarUrl"].is_null());
    assert!(cleared["githubUrl"].is_null());
    assert_eq!(cleared["linkedinUrl"], "https://www.linkedin.com/in/defy27");

    // Reverse-FK cleanup.
    cleanup_user_audits(
        &db,
        &[
            admin_fx.user.id,
            oc_fx.user.id,
            sponsor_fx.user.id,
            participant_fx.user.id,
        ],
    )
    .await;
    participant_fx.cleanup(&db).await;
    sponsor_fx.cleanup(&db).await;
    oc_fx.cleanup(&db).await;
    admin_fx.cleanup(&db).await;
}

#[tokio::test]
async fn users_profile_concurrent_patch_serializes_cleanly() {
    let (db, _) = common::setup_test_db().await;
    let user_fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));

    let (r1, r2) = tokio::join!(
        common::send(
            app.clone(),
            authed_patch(
                "/api/v1/users/me",
                &user_fx.session_token,
                &user_fx.csrf_token,
                json!({ "githubUrl": "https://github.com/concurrent-user" }),
            ),
        ),
        common::send(
            app.clone(),
            authed_patch(
                "/api/v1/users/me",
                &user_fx.session_token,
                &user_fx.csrf_token,
                json!({ "linkedinUrl": "https://www.linkedin.com/in/concurrent-user" }),
            ),
        ),
    );
    assert_eq!(r1.0, StatusCode::OK);
    assert_eq!(r2.0, StatusCode::OK);

    // Neither concurrent PATCH may overwrite/lose the other field (FOR UPDATE row lock).
    let (status, _, body) =
        common::send(app, authed_get("/api/v1/users/me", &user_fx.session_token)).await;
    assert_eq!(status, StatusCode::OK);
    let me = common::parse_json(&body);
    assert_eq!(me["githubUrl"], "https://github.com/concurrent-user");
    assert_eq!(
        me["linkedinUrl"],
        "https://www.linkedin.com/in/concurrent-user"
    );

    let audits = audit_logs::Entity::find()
        .filter(audit_logs::Column::TargetId.eq(user_fx.user.id))
        .filter(audit_logs::Column::Action.eq("USER_PROFILE_UPDATED"))
        .all(&db)
        .await
        .unwrap();
    assert_eq!(audits.len(), 2);

    cleanup_user_audits(&db, &[user_fx.user.id]).await;
    user_fx.cleanup(&db).await;
}

#[tokio::test]
async fn users_profile_security_validation_revocation_and_redaction() {
    let (db, _) = common::setup_test_db().await;
    let active_fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let revoked_fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let disabled_fx = common::TestUserSession::create(&db, PlatformRole::Oc).await;

    let prod_app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));
    let dev_app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Development),
    ));

    // 1. Unauthenticated access to /me -> 401.
    let (status, _, _) = common::send(prod_app.clone(), public_get("/api/v1/users/me")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let unauth_patch = Request::builder()
        .method("PATCH")
        .uri("/api/v1/users/me")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"displayName":"Hack"}"#))
        .unwrap();
    let (status, _, _) = common::send(prod_app.clone(), unauth_patch).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // 2. Missing CSRF header, wrong CSRF token, and bad Origin -> 403.
    let no_csrf = Request::builder()
        .method("PATCH")
        .uri("/api/v1/users/me")
        .header(header::CONTENT_TYPE, "application/json")
        .header(
            header::COOKIE,
            format!("hackathon_session={}", active_fx.session_token),
        )
        .header("origin", "http://localhost:5173")
        .body(Body::from(r#"{"displayName":"NoCsrf"}"#))
        .unwrap();
    let (status, _, _) = common::send(prod_app.clone(), no_csrf).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, _) = common::send(
        prod_app.clone(),
        authed_patch(
            "/api/v1/users/me",
            &active_fx.session_token,
            "wrong-csrf-token",
            json!({ "displayName": "BadCsrf" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let bad_origin = Request::builder()
        .method("PATCH")
        .uri("/api/v1/users/me")
        .header(header::CONTENT_TYPE, "application/json")
        .header(
            header::COOKIE,
            format!("hackathon_session={}", active_fx.session_token),
        )
        .header("origin", "https://evil.example.com")
        .header("x-csrf-token", &active_fx.csrf_token)
        .body(Body::from(r#"{"displayName":"BadOrigin"}"#))
        .unwrap();
    let (status, _, _) = common::send(prod_app.clone(), bad_origin).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // 3. Invalid payloads -> 422.
    for payload in [
        json!({}),
        json!({ "displayName": "   " }),
        json!({ "displayName": "Bad\0Name" }),
        json!({ "displayName": "a".repeat(101) }),
        json!({ "avatarUrl": "javascript:alert(1)" }),
        json!({ "githubUrl": "ftp://example.com/u" }),
        json!({ "linkedinUrl": format!("https://example.com/{}", "a".repeat(2048)) }),
        json!({ "githubUrl": "https://user:pass@example.com/u" }),
        json!({ "avatarUrl": "https://example.com/\0" }),
        json!({ "githubUrl": "https://example.com/a b" }),
    ] {
        let (status, _, _) = common::send(
            prod_app.clone(),
            authed_patch(
                "/api/v1/users/me",
                &active_fx.session_token,
                &active_fx.csrf_token,
                payload,
            ),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    // Multiple invalid URLs report all field errors in one 422 response.
    let (status, _, body) = common::send(
        prod_app.clone(),
        authed_patch(
            "/api/v1/users/me",
            &active_fx.session_token,
            &active_fx.csrf_token,
            json!({
                "avatarUrl": "javascript:alert(1)",
                "githubUrl": "ftp://github.com/u"
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let err_fields = common::parse_json(&body)["error"]["fields"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(err_fields.len(), 2);

    // 4. Unknown field / mass-assignment attempt -> 400 with prod redaction vs dev detail.
    let mass_assign = json!({ "displayName": "Attacker", "role": "ADMIN" });
    let (prod_status, _, prod_body) = common::send(
        prod_app.clone(),
        authed_patch(
            "/api/v1/users/me",
            &active_fx.session_token,
            &active_fx.csrf_token,
            mass_assign.clone(),
        ),
    )
    .await;
    let (dev_status, _, dev_body) = common::send(
        dev_app,
        authed_patch(
            "/api/v1/users/me",
            &active_fx.session_token,
            &active_fx.csrf_token,
            mass_assign,
        ),
    )
    .await;
    assert_eq!(prod_status, StatusCode::BAD_REQUEST);
    assert_eq!(dev_status, StatusCode::BAD_REQUEST);
    let prod_msg = common::parse_json(&prod_body)["error"]["message"]
        .as_str()
        .unwrap()
        .to_string();
    let dev_msg = common::parse_json(&dev_body)["error"]["message"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        !prod_msg.contains("role") && !prod_msg.contains("unknown field"),
        "production error leaked parser detail: {prod_msg}"
    );
    assert!(
        dev_msg.contains("role") || dev_msg.contains("unknown field"),
        "development error should include diagnostic detail: {dev_msg}"
    );

    // 5. Oversized JSON payload (> 64 KiB) -> 413 PAYLOAD_TOO_LARGE.
    let oversized = json!({ "displayName": "x".repeat(70 * 1024) });
    let (status, _, _) = common::send(
        prod_app.clone(),
        authed_patch(
            "/api/v1/users/me",
            &active_fx.session_token,
            &active_fx.csrf_token,
            oversized,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);

    // 6. Invalid UUID -> 400; nonexistent UUID -> 404.
    let (status, _, _) =
        common::send(prod_app.clone(), public_get("/api/v1/users/not-a-uuid")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _, _) = common::send(
        prod_app.clone(),
        public_get(&format!("/api/v1/users/{}", Uuid::new_v4())),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // 7. Revoked allowlist user fails closed (401 on /me, 404 on public lookup).
    let mut entry: allowlist::ActiveModel = revoked_fx.allowlist.clone().into();
    entry.revoked_at = Set(Some(Utc::now().fixed_offset()));
    allowlist::Entity::update(entry).exec(&db).await.unwrap();

    let (status, _, _) = common::send(
        prod_app.clone(),
        authed_get("/api/v1/users/me", &revoked_fx.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _, _) = common::send(
        prod_app.clone(),
        authed_patch(
            "/api/v1/users/me",
            &revoked_fx.session_token,
            &revoked_fx.csrf_token,
            json!({ "displayName": "Ghost" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _, _) = common::send(
        prod_app.clone(),
        public_get(&format!("/api/v1/users/{}", revoked_fx.user.id)),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // 8. Disabled user fails closed (401 on /me, 404 on public lookup).
    let mut disabled_user: users::ActiveModel = disabled_fx.user.clone().into();
    disabled_user.disabled_at = Set(Some(Utc::now().fixed_offset()));
    users::Entity::update(disabled_user)
        .exec(&db)
        .await
        .unwrap();

    let (status, _, _) = common::send(
        prod_app.clone(),
        authed_get("/api/v1/users/me", &disabled_fx.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _, _) = common::send(
        prod_app.clone(),
        authed_patch(
            "/api/v1/users/me",
            &disabled_fx.session_token,
            &disabled_fx.csrf_token,
            json!({ "displayName": "Disabled" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _, _) = common::send(
        prod_app,
        public_get(&format!("/api/v1/users/{}", disabled_fx.user.id)),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    cleanup_user_audits(
        &db,
        &[active_fx.user.id, revoked_fx.user.id, disabled_fx.user.id],
    )
    .await;
    disabled_fx.cleanup(&db).await;
    revoked_fx.cleanup(&db).await;
    active_fx.cleanup(&db).await;
}
