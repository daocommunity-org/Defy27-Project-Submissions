//! Integration and adversarial tests for Event Settings (`/api/v1/event`,
//! `/api/v1/admin/event`) and reusable time-window guards.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::{Duration, Utc};
use project_submission::config::AppEnv;
use project_submission::errors::AppError;
use project_submission::models::enums::PlatformRole;
use project_submission::models::{audit_logs, event_settings};
use project_submission::routes::create_router;
use project_submission::services::common::event::{assert_event_window_open, assert_showcase_open};
use project_submission::state::AppState;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectOptions, ConnectionTrait, Database, DatabaseConnection,
    EntityTrait, QueryFilter, Set,
};
use serde_json::{Value, json};

const EVENT_LOCK_KEY: i64 = 727_004;

struct EventSettingsGuard {
    lock_conn: DatabaseConnection,
    previous: Option<event_settings::Model>,
}

impl EventSettingsGuard {
    async fn acquire(db: &DatabaseConnection, database_url: &str) -> Self {
        let mut opts = ConnectOptions::new(database_url.to_string());
        opts.max_connections(1).min_connections(1);
        let lock_conn = Database::connect(opts)
            .await
            .expect("failed to open event advisory lock connection");
        lock_conn
            .execute_unprepared(&format!("SELECT pg_advisory_lock({EVENT_LOCK_KEY})"))
            .await
            .expect("failed to acquire event advisory lock");

        let previous = event_settings::Entity::find_by_id(true)
            .one(db)
            .await
            .expect("failed to read existing event_settings");

        if previous.is_some() {
            event_settings::Entity::delete_by_id(true)
                .exec(db)
                .await
                .expect("failed to clear event_settings for test");
        }

        Self {
            lock_conn,
            previous,
        }
    }

    async fn restore(self, db: &DatabaseConnection) {
        event_settings::Entity::delete_by_id(true)
            .exec(db)
            .await
            .expect("failed to delete test event_settings");

        if let Some(prev) = self.previous {
            let active = event_settings::ActiveModel {
                singleton: Set(true),
                name: Set(prev.name),
                timezone: Set(prev.timezone),
                rules_version: Set(prev.rules_version),
                rules_markdown: Set(prev.rules_markdown),
                start_at: Set(prev.start_at),
                end_at: Set(prev.end_at),
                showcase_release_at: Set(prev.showcase_release_at),
                min_team_size: Set(prev.min_team_size),
                max_team_size: Set(prev.max_team_size),
                created_at: Set(prev.created_at),
                created_by: Set(prev.created_by),
                updated_at: Set(prev.updated_at),
                updated_by: Set(prev.updated_by),
            };
            active
                .insert(db)
                .await
                .expect("failed to restore previous event_settings");
        }

        let _ = self
            .lock_conn
            .execute_unprepared(&format!("SELECT pg_advisory_unlock({EVENT_LOCK_KEY})"))
            .await;
    }
}

fn patch_event_req(session_token: &str, csrf_token: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method("PATCH")
        .uri("/api/v1/admin/event")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, format!("hackathon_session={session_token}"))
        .header("origin", "http://localhost:5173")
        .header("x-csrf-token", csrf_token)
        .body(Body::from(serde_json::to_vec(&body).unwrap()))
        .unwrap()
}

fn get_event_req() -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri("/api/v1/event")
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn event_settings_lifecycle_invariants_and_guards() {
    let (db, config) = common::setup_test_db().await;
    let event_guard = EventSettingsGuard::acquire(&db, &config.database_url).await;
    let admin_fx = common::TestAdminSession::create(&db, &config.database_url).await;

    let prod_app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));
    let dev_app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Development),
    ));

    // 1. Unconfigured state: GET returns 404 (redacted in prod, diagnostic in dev); guards fail closed.
    let (status, headers, body) = common::send(prod_app.clone(), get_event_req()).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
    let prod_404 = common::parse_json(&body);
    assert_eq!(prod_404["error"]["code"], "NOT_FOUND");
    assert_eq!(prod_404["error"]["message"], "Resource not found");

    let (status, _, body) = common::send(dev_app, get_event_req()).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(
        common::parse_json(&body)["error"]["message"]
            .as_str()
            .unwrap()
            .contains("event settings not configured")
    );

    let now = Utc::now().fixed_offset();
    assert!(matches!(
        assert_event_window_open(&db, now).await,
        Err(AppError::Forbidden(_))
    ));
    assert!(matches!(
        assert_showcase_open(&db, now).await,
        Err(AppError::Forbidden(_))
    ));

    // 2. Initial creation requires startAt, endAt, and mandatory showcaseReleaseAt.
    let start_future = now + Duration::hours(2);
    let end_future = now + Duration::hours(26);
    let showcase_future = now + Duration::hours(30);

    let (status, _, body) = common::send(
        prod_app.clone(),
        patch_event_req(
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "startAt": start_future, "endAt": end_future }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let err = common::parse_json(&body);
    assert!(
        err["error"]["fields"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["path"] == "showcaseReleaseAt" && f["code"] == "required")
    );

    let (status, _, body) = common::send(
        prod_app.clone(),
        patch_event_req(
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "showcaseReleaseAt": showcase_future }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let missing_json = common::parse_json(&body);
    let missing_paths: Vec<&str> = missing_json["error"]["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["path"].as_str().unwrap())
        .collect();
    assert!(missing_paths.contains(&"startAt"));
    assert!(missing_paths.contains(&"endAt"));

    // Valid minimal initial payload applies defaults min=4, max=6, name="Defy '27", timezone="Asia/Kolkata".
    let (status, headers, body) = common::send(
        prod_app.clone(),
        patch_event_req(
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({
                "startAt": start_future,
                "endAt": end_future,
                "showcaseReleaseAt": showcase_future
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
    let created = common::parse_json(&body);
    assert_eq!(created["name"], "Defy '27");
    assert_eq!(created["timezone"], "Asia/Kolkata");
    assert_eq!(created["minTeamSize"], 4);
    assert_eq!(created["maxTeamSize"], 6);
    assert_eq!(created["phase"], "UPCOMING");
    assert_eq!(created["submissionsOpen"], false);
    assert_eq!(created["showcaseOpen"], false);
    assert_eq!(created["createdBy"], admin_fx.user.id.to_string());
    assert_eq!(created["updatedBy"], admin_fx.user.id.to_string());
    let initial_created_at = created["createdAt"].as_str().unwrap().to_string();

    let created_audit = audit_logs::Entity::find()
        .filter(audit_logs::Column::ActorId.eq(admin_fx.user.id))
        .filter(audit_logs::Column::Action.eq("EVENT_SETTINGS_CREATED"))
        .one(&db)
        .await
        .unwrap();
    assert!(created_audit.is_some());

    // 3. Public GET omits internal actor UUIDs and emits Cache-Control: no-store.
    let (status, headers, body) = common::send(prod_app.clone(), get_event_req()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
    let public_json = common::parse_json(&body);
    assert_eq!(public_json["phase"], "UPCOMING");
    assert_eq!(public_json["submissionsOpen"], false);
    assert_eq!(public_json["showcaseOpen"], false);
    assert!(public_json.get("createdBy").is_none());
    assert!(public_json.get("updatedBy").is_none());
    assert!(public_json.get("createdAt").is_none());

    // 4. Empty update & cross-field / partial invariant failures -> 422.
    let invalid_updates = vec![
        json!({}),
        json!({ "name": "   " }),
        json!({ "timezone": "\t\n" }),
        json!({ "rulesVersion": " \r\n " }),
        json!({ "name": "Defy\u{0000}27" }),
        json!({ "rulesMarkdown": "ok\u{0000}bad" }),
        json!({ "rulesMarkdown": "x".repeat(50_001) }),
        json!({ "startAt": end_future, "endAt": start_future }),
        json!({ "startAt": start_future, "endAt": start_future }),
        // Mixed timezone offsets representing the exact same instant (endAt == startAt):
        json!({
            "startAt": "2027-01-10T10:00:00+00:00",
            "endAt": "2027-01-10T15:30:00+05:30",
            "showcaseReleaseAt": "2027-01-10T16:00:00+05:30"
        }),
        json!({ "showcaseReleaseAt": end_future - Duration::seconds(1) }),
        json!({ "minTeamSize": 0 }),
        json!({ "maxTeamSize": 21 }),
        json!({ "minTeamSize": 7, "maxTeamSize": 5 }),
        // Partial update breaking existing maxTeamSize=6 invariant:
        json!({ "minTeamSize": 8 }),
        // Partial update moving endAt past existing showcaseReleaseAt:
        json!({ "endAt": showcase_future + Duration::hours(1) }),
    ];
    for payload in invalid_updates {
        let (status, _, _) = common::send(
            prod_app.clone(),
            patch_event_req(
                &admin_fx.session_token,
                &admin_fx.csrf_token,
                payload.clone(),
            ),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "expected 422 for payload={payload}"
        );
    }

    // 5. Valid partial update preserves createdAt/createdBy, updates fields, emits audit log.
    let active_start = now - Duration::hours(1);
    let active_end = now + Duration::hours(2);
    let later_showcase = now + Duration::hours(3);
    let (status, _, body) = common::send(
        prod_app.clone(),
        patch_event_req(
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({
                "name": "  Defy '27 Final  ",
                "rulesMarkdown": "# Be excellent",
                "startAt": active_start,
                "endAt": active_end,
                "showcaseReleaseAt": later_showcase
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let updated = common::parse_json(&body);
    assert_eq!(updated["name"], "Defy '27 Final");
    assert_eq!(updated["rulesMarkdown"], "# Be excellent");
    assert_eq!(updated["phase"], "ACTIVE");
    assert_eq!(updated["submissionsOpen"], true);
    assert_eq!(updated["showcaseOpen"], false);
    assert_eq!(updated["createdAt"], initial_created_at);
    assert_eq!(updated["createdBy"], admin_fx.user.id.to_string());
    assert_eq!(updated["updatedBy"], admin_fx.user.id.to_string());

    let updated_audit = audit_logs::Entity::find()
        .filter(audit_logs::Column::ActorId.eq(admin_fx.user.id))
        .filter(audit_logs::Column::Action.eq("EVENT_SETTINGS_UPDATED"))
        .one(&db)
        .await
        .unwrap()
        .expect("expected EVENT_SETTINGS_UPDATED audit log");
    let changed = updated_audit.metadata["changedFields"].as_array().unwrap();
    assert!(changed.iter().any(|v| v == "name"));
    assert!(changed.iter().any(|v| v == "rulesMarkdown"));

    // Public GET reflects ACTIVE phase.
    let (status, _, body) = common::send(prod_app.clone(), get_event_req()).await;
    assert_eq!(status, StatusCode::OK);
    let active_public = common::parse_json(&body);
    assert_eq!(active_public["phase"], "ACTIVE");
    assert_eq!(active_public["submissionsOpen"], true);
    assert_eq!(active_public["showcaseOpen"], false);

    // 6. Reusable time-window guards check exact boundaries.
    assert!(matches!(
        assert_event_window_open(&db, active_start - Duration::seconds(1)).await,
        Err(AppError::Forbidden(_))
    ));
    assert!(assert_event_window_open(&db, active_start).await.is_ok());
    assert!(assert_event_window_open(&db, now).await.is_ok());
    assert!(matches!(
        assert_event_window_open(&db, active_end).await,
        Err(AppError::Forbidden(_))
    ));
    assert!(matches!(
        assert_showcase_open(&db, later_showcase - Duration::seconds(1)).await,
        Err(AppError::Forbidden(_))
    ));
    assert!(assert_showcase_open(&db, later_showcase).await.is_ok());

    // Exact allowed boundaries (min=1, max=20, showcaseReleaseAt == endAt) and
    // multi-byte UTF-8 rulesMarkdown > 64 KiB (25,000 Devanagari chars ~75 KiB) succeed.
    let utf8_rules = "अ".repeat(25_000);
    assert!(utf8_rules.len() > 64 * 1024);
    let (status, _, body) = common::send(
        prod_app.clone(),
        patch_event_req(
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({
                "minTeamSize": 1,
                "maxTeamSize": 20,
                "endAt": active_end,
                "showcaseReleaseAt": active_end,
                "rulesMarkdown": utf8_rules
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let boundary = common::parse_json(&body);
    assert_eq!(boundary["minTeamSize"], 1);
    assert_eq!(boundary["maxTeamSize"], 20);
    assert_eq!(boundary["showcaseReleaseAt"], boundary["endAt"]);

    // Ended phase with showcase open reflects ENDED + submissionsOpen=false + showcaseOpen=true.
    let (status, _, body) = common::send(
        prod_app,
        patch_event_req(
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({
                "startAt": now - Duration::hours(10),
                "endAt": now - Duration::hours(2),
                "showcaseReleaseAt": now - Duration::hours(1)
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let ended = common::parse_json(&body);
    assert_eq!(ended["phase"], "ENDED");
    assert_eq!(ended["submissionsOpen"], false);
    assert_eq!(ended["showcaseOpen"], true);

    event_guard.restore(&db).await;
    admin_fx.cleanup(&db).await;
}

#[tokio::test]
async fn event_settings_admin_endpoint_enforces_rbac_csrf_unknown_fields_and_body_limits() {
    let (db, config) = common::setup_test_db().await;
    let event_guard = EventSettingsGuard::acquire(&db, &config.database_url).await;
    let admin_fx = common::TestAdminSession::create(&db, &config.database_url).await;
    let oc_fx = common::TestUserSession::create(&db, PlatformRole::Oc).await;
    let sponsor_fx = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let part_fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));

    // Unauthenticated -> 401.
    let req = Request::builder()
        .method("PATCH")
        .uri("/api/v1/admin/event")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"name":"Hack"}"#))
        .unwrap();
    let (status, _, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // PARTICIPANT, SPONSOR, and OC -> 403.
    for fx in [&part_fx, &sponsor_fx, &oc_fx] {
        let (status, _, _) = common::send(
            app.clone(),
            patch_event_req(&fx.session_token, &fx.csrf_token, json!({ "name": "Nope" })),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }

    // Missing CSRF token as ADMIN -> 403.
    let req = Request::builder()
        .method("PATCH")
        .uri("/api/v1/admin/event")
        .header(header::CONTENT_TYPE, "application/json")
        .header(
            header::COOKIE,
            format!("hackathon_session={}", admin_fx.session_token),
        )
        .header("origin", "http://localhost:5173")
        .body(Body::from(r#"{"name":"No CSRF"}"#))
        .unwrap();
    let (status, _, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Bad Origin as ADMIN -> 403.
    let req = Request::builder()
        .method("PATCH")
        .uri("/api/v1/admin/event")
        .header(header::CONTENT_TYPE, "application/json")
        .header(
            header::COOKIE,
            format!("hackathon_session={}", admin_fx.session_token),
        )
        .header("origin", "https://evil.example.com")
        .header("x-csrf-token", &admin_fx.csrf_token)
        .body(Body::from(r#"{"name":"Evil Origin"}"#))
        .unwrap();
    let (status, _, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Unknown fields (mass assignment attempt) -> 400.
    for payload in [
        json!({ "singleton": false }),
        json!({ "createdBy": part_fx.user.id }),
    ] {
        let (status, _, body) = common::send(
            app.clone(),
            patch_event_req(&admin_fx.session_token, &admin_fx.csrf_token, payload),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(common::parse_json(&body)["error"]["code"], "BAD_REQUEST");
    }

    // Oversized body (256 KiB + 1) via Content-Length and chunked/streaming -> 413.
    let big = vec![b'a'; 256 * 1024 + 1];
    let cl_req = Request::builder()
        .method("PATCH")
        .uri("/api/v1/admin/event")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CONTENT_LENGTH, big.len())
        .body(Body::from(big.clone()))
        .unwrap();
    let (status, _, body) = common::send(app.clone(), cl_req).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(
        common::parse_json(&body)["error"]["code"],
        "PAYLOAD_TOO_LARGE"
    );

    let stream_req = Request::builder()
        .method("PATCH")
        .uri("/api/v1/admin/event")
        .header(header::CONTENT_TYPE, "application/json")
        .header(
            header::COOKIE,
            format!("hackathon_session={}", admin_fx.session_token),
        )
        .header("origin", "http://localhost:5173")
        .header("x-csrf-token", &admin_fx.csrf_token)
        .body(Body::from_stream(Body::from(big).into_data_stream()))
        .unwrap();
    let (status, _, body) = common::send(app, stream_req).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(
        common::parse_json(&body)["error"]["code"],
        "PAYLOAD_TOO_LARGE"
    );

    event_guard.restore(&db).await;
    part_fx.cleanup(&db).await;
    sponsor_fx.cleanup(&db).await;
    oc_fx.cleanup(&db).await;
    admin_fx.cleanup(&db).await;
}
