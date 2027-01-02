//! Integration and adversarial tests for Teams & Membership (`/api/v1/teams`, `/api/v1/admin/teams`).

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::{Duration, Utc};
use project_submission::config::AppEnv;
use project_submission::models::enums::PlatformRole;
use project_submission::models::{allowlist, audit_logs, event_settings, team_members, teams};
use project_submission::routes::create_router;
use project_submission::state::AppState;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectOptions, ConnectionTrait, Database, DatabaseConnection,
    EntityTrait, QueryFilter, Set,
};
use serde_json::{Value, json};
use uuid::Uuid;

const EVENT_LOCK_KEY: i64 = 727_004;

struct EventWindowGuard {
    lock_conn: DatabaseConnection,
    previous: Option<event_settings::Model>,
}

impl EventWindowGuard {
    async fn set_window(
        db: &DatabaseConnection,
        database_url: &str,
        start_offset_hours: i64,
        end_offset_hours: i64,
        min_team_size: i32,
        max_team_size: i32,
    ) -> Self {
        let mut opts = ConnectOptions::new(database_url.to_string());
        opts.max_connections(1).min_connections(1);
        let lock_conn = Database::connect(opts)
            .await
            .expect("failed to open event lock connection");
        lock_conn
            .execute_unprepared(&format!("SELECT pg_advisory_lock({EVENT_LOCK_KEY})"))
            .await
            .expect("failed to acquire event advisory lock");

        let previous = event_settings::Entity::find_by_id(true)
            .one(db)
            .await
            .expect("failed to inspect event_settings");
        if previous.is_some() {
            event_settings::Entity::delete_by_id(true)
                .exec(db)
                .await
                .expect("failed to clear event_settings");
        }

        let now = Utc::now().fixed_offset();
        event_settings::ActiveModel {
            singleton: Set(true),
            name: Set("Defy '27 Teams Test".to_string()),
            timezone: Set("Asia/Kolkata".to_string()),
            rules_version: Set("1.0".to_string()),
            rules_markdown: Set(String::new()),
            start_at: Set(now + Duration::hours(start_offset_hours)),
            end_at: Set(now + Duration::hours(end_offset_hours)),
            showcase_release_at: Set(now + Duration::hours(end_offset_hours + 2)),
            min_team_size: Set(min_team_size),
            max_team_size: Set(max_team_size),
            submissions_open: Set(start_offset_hours <= 0 && end_offset_hours > 0),
            showcase_open: Set(false),
            created_at: Set(now),
            created_by: Set(None),
            updated_at: Set(now),
            updated_by: Set(None),
        }
        .insert(db)
        .await
        .expect("failed to seed event_settings");

        Self {
            lock_conn,
            previous,
        }
    }

    async fn update_window(
        &self,
        db: &DatabaseConnection,
        start_offset_hours: i64,
        end_offset_hours: i64,
        min_team_size: i32,
        max_team_size: i32,
    ) {
        let now = Utc::now().fixed_offset();
        let existing = event_settings::Entity::find_by_id(true)
            .one(db)
            .await
            .unwrap()
            .unwrap();
        let mut active: event_settings::ActiveModel = existing.into();
        active.start_at = Set(now + Duration::hours(start_offset_hours));
        active.end_at = Set(now + Duration::hours(end_offset_hours));
        active.showcase_release_at = Set(now + Duration::hours(end_offset_hours + 2));
        active.min_team_size = Set(min_team_size);
        active.max_team_size = Set(max_team_size);
        active.submissions_open = Set(start_offset_hours <= 0 && end_offset_hours > 0);
        active.updated_at = Set(now);
        active.update(db).await.unwrap();
    }

    async fn restore(self, db: &DatabaseConnection) {
        event_settings::Entity::delete_by_id(true)
            .exec(db)
            .await
            .expect("failed to clear test event_settings");

        if let Some(prev) = self.previous {
            event_settings::ActiveModel {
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
                submissions_open: Set(prev.submissions_open),
                showcase_open: Set(prev.showcase_open),
                created_at: Set(prev.created_at),
                created_by: Set(prev.created_by),
                updated_at: Set(prev.updated_at),
                updated_by: Set(prev.updated_by),
            }
            .insert(db)
            .await
            .expect("failed to restore event_settings");
        }

        let _ = self
            .lock_conn
            .execute_unprepared(&format!("SELECT pg_advisory_unlock({EVENT_LOCK_KEY})"))
            .await;
    }
}

fn authed_json(
    method: &str,
    uri: &str,
    session_token: &str,
    csrf_token: &str,
    body: Value,
) -> Request<Body> {
    let bytes = serde_json::to_vec(&body).unwrap();
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CONTENT_LENGTH, bytes.len())
        .header(header::COOKIE, format!("hackathon_session={session_token}"))
        .header("origin", "http://localhost:5173")
        .header("x-csrf-token", csrf_token)
        .body(Body::from(bytes))
        .unwrap()
}

fn authed_empty(method: &str, uri: &str, session_token: &str, csrf_token: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::COOKIE, format!("hackathon_session={session_token}"))
        .header("origin", "http://localhost:5173")
        .header("x-csrf-token", csrf_token)
        .body(Body::empty())
        .unwrap()
}

fn authed_get(uri: &str, session_token: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .header(header::COOKIE, format!("hackathon_session={session_token}"))
        .body(Body::empty())
        .unwrap()
}

async fn cleanup_team_ids(db: &DatabaseConnection, team_ids: &[Uuid]) {
    if team_ids.is_empty() {
        return;
    }
    audit_logs::Entity::delete_many()
        .filter(audit_logs::Column::TargetId.is_in(team_ids.iter().copied()))
        .exec(db)
        .await
        .unwrap();
    team_members::Entity::delete_many()
        .filter(team_members::Column::TeamId.is_in(team_ids.iter().copied()))
        .exec(db)
        .await
        .unwrap();
    teams::Entity::delete_many()
        .filter(teams::Column::Id.is_in(team_ids.iter().copied()))
        .exec(db)
        .await
        .unwrap();
}

#[tokio::test]
async fn teams_full_lifecycle_window_guards_and_admin_visibility() {
    let (db, config) = common::setup_test_db().await;
    let event_guard = EventWindowGuard::set_window(&db, &config.database_url, -1, 24, 2, 2).await;

    let admin_fx = common::TestAdminSession::create(&db, &config.database_url).await;
    let oc_fx = common::TestUserSession::create(&db, PlatformRole::Oc).await;
    let sponsor_fx = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let p1 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p2 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p3 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p4 = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));
    let mut created_team_ids = Vec::new();

    // 1. P1 creates a team -> 201, leader sees joinCode, memberCount=1, meetsMinSize=false.
    let team_name = format!("Alpha {}", &Uuid::new_v4().to_string()[..8]);
    let (status, headers, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams",
            &p1.session_token,
            &p1.csrf_token,
            json!({ "name": format!("  {team_name}  ") }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
    let created = common::parse_json(&body);
    let team_id = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();
    created_team_ids.push(team_id);
    assert_eq!(created["name"], team_name);
    let code1 = created["joinCode"].as_str().unwrap().to_string();
    assert_eq!(code1.len(), 10);
    assert_eq!(created["memberCount"], 1);
    assert_eq!(created["meetsMinSize"], false);

    // Case-insensitive duplicate team name -> 409.
    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams",
            &p2.session_token,
            &p2.csrf_token,
            json!({ "name": team_name.to_uppercase() }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // P1 cannot create a second team -> 409.
    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams",
            &p1.session_token,
            &p1.csrf_token,
            json!({ "name": format!("Second {}", &Uuid::new_v4().to_string()[..8]) }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // 2. P2 joins via lowercase join code -> 200, joinCode hidden from non-leader, meetsMinSize=true.
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams/join",
            &p2.session_token,
            &p2.csrf_token,
            json!({ "joinCode": code1.to_lowercase() }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let joined = common::parse_json(&body);
    assert!(joined.get("joinCode").is_none());
    assert_eq!(joined["memberCount"], 2);
    assert_eq!(joined["meetsMinSize"], true);

    // P2 GET /api/v1/teams/me hides joinCode; P1 GET /api/v1/teams/me shows joinCode.
    let (status, _, body) = common::send(
        app.clone(),
        authed_get("/api/v1/teams/me", &p2.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(common::parse_json(&body).get("joinCode").is_none());

    let (status, _, body) = common::send(
        app.clone(),
        authed_get("/api/v1/teams/me", &p1.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(common::parse_json(&body)["joinCode"], code1);

    // P3 joining full team (maxTeamSize=2) -> 409.
    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams/join",
            &p3.session_token,
            &p3.csrf_token,
            json!({ "joinCode": &code1 }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // 3. OC and ADMIN can see ALL teams (including joinCode, members[], audit cols, search by name/code/email).
    for viewer in [&oc_fx.session_token, &admin_fx.session_token] {
        let (status, headers, body) = common::send(
            app.clone(),
            authed_get(&format!("/api/v1/admin/teams?q={}", p2.user.email), viewer),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
        let list = common::parse_json(&body);
        assert_eq!(list["items"].as_array().unwrap().len(), 1);
        let item = &list["items"][0];
        assert_eq!(item["id"], team_id.to_string());
        assert_eq!(item["joinCode"], code1);
        assert_eq!(item["members"].as_array().unwrap().len(), 2);
        assert_eq!(item["members"][0]["isLeader"], true);
        assert_eq!(item["createdBy"], p1.user.id.to_string());
    }

    // Search by joinCode and filter validSize=true/false.
    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/admin/teams?q={code1}&validSize=true&minMembers=2&maxMembers=2"),
            &oc_fx.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        common::parse_json(&body)["items"].as_array().unwrap().len(),
        1
    );

    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/admin/teams?q={code1}&validSize=false"),
            &oc_fx.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        common::parse_json(&body)["items"].as_array().unwrap().len(),
        0
    );

    // Get single team as OC.
    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/admin/teams/{team_id}"),
            &oc_fx.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(common::parse_json(&body)["joinCode"], code1);

    // PARTICIPANT and SPONSOR cannot access /api/v1/admin/teams*.
    for fx in [&p1, &sponsor_fx] {
        let (status, _, _) = common::send(
            app.clone(),
            authed_get("/api/v1/admin/teams", &fx.session_token),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }

    // Admin query validation errors -> 422 (incl. NUL byte & offset overflow).
    for query in [
        "limit=101",
        "minMembers=5&maxMembers=3",
        "q=%00",
        &format!("page={}", u64::MAX),
        &format!("q={}", "x".repeat(201)),
    ] {
        let (status, _, _) = common::send(
            app.clone(),
            authed_get(
                &format!("/api/v1/admin/teams?{query}"),
                &oc_fx.session_token,
            ),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "query={query}");
    }

    // LIKE wildcard escaping: '%' must NOT match unrelated teams.
    let (status, _, body) = common::send(
        app.clone(),
        authed_get("/api/v1/admin/teams?q=%25", &oc_fx.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        common::parse_json(&body)["items"].as_array().unwrap().len(),
        0
    );

    // 4. Leader rotates joinCode & renames -> old code returns 404, new code works.
    let renamed = format!("Beta {}", &Uuid::new_v4().to_string()[..8]);
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/teams/{team_id}"),
            &p1.session_token,
            &p1.csrf_token,
            json!({ "name": &renamed, "rotateJoinCode": true }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let updated = common::parse_json(&body);
    let code2 = updated["joinCode"].as_str().unwrap().to_string();
    assert_ne!(code1, code2);
    assert_eq!(updated["name"], renamed);

    // Leader kicks P2 -> 204; P2 old code fails 404; P3 joins with new code2 -> 200.
    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "DELETE",
            &format!("/api/v1/teams/{team_id}/members/{}", p2.user.id),
            &p1.session_token,
            &p1.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams/join",
            &p3.session_token,
            &p3.csrf_token,
            json!({ "joinCode": &code1 }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams/join",
            &p3.session_token,
            &p3.csrf_token,
            json!({ "joinCode": &code2 }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Leader with members cannot /leave (409).
    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "POST",
            "/api/v1/teams/leave",
            &p1.session_token,
            &p1.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Transfer leadership to non-member P2 -> 422.
    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/teams/{team_id}"),
            &p1.session_token,
            &p1.csrf_token,
            json!({ "leaderId": p2.user.id }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Empty PATCH and self leadership transfer are rejected (422 / 409).
    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/teams/{team_id}"),
            &p1.session_token,
            &p1.csrf_token,
            json!({}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/teams/{team_id}"),
            &p1.session_token,
            &p1.csrf_token,
            json!({ "leaderId": p1.user.id }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Combined leadership transfer + joinCode rotation -> outgoing leader does NOT see the new joinCode.
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/teams/{team_id}"),
            &p1.session_token,
            &p1.csrf_token,
            json!({ "leaderId": p3.user.id, "rotateJoinCode": true }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let transferred = common::parse_json(&body);
    assert_eq!(transferred["leaderId"], p3.user.id.to_string());
    assert!(transferred.get("joinCode").is_none());

    // Confirm P3 (new leader) sees a freshly rotated joinCode != code2.
    let (status, _, body) = common::send(
        app.clone(),
        authed_get("/api/v1/teams/me", &p3.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_ne!(common::parse_json(&body)["joinCode"], code2);

    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "POST",
            "/api/v1/teams/leave",
            &p1.session_token,
            &p1.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // Non-leader / solo leader leave disbands team -> GET /me returns 404.
    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "POST",
            "/api/v1/teams/leave",
            &p3.session_token,
            &p3.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _, _) = common::send(
        app.clone(),
        authed_get("/api/v1/teams/me", &p3.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // 5. Disband endpoint + IDOR / RBAC / validation / body limits.
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams",
            &p4.session_token,
            &p4.csrf_token,
            json!({ "name": format!("Gamma {}", &Uuid::new_v4().to_string()[..8]) }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let team2_id = Uuid::parse_str(common::parse_json(&body)["id"].as_str().unwrap()).unwrap();
    created_team_ids.push(team2_id);

    // Non-leader P1 cannot PATCH, kick, or DELETE team2 (403).
    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/teams/{team2_id}"),
            &p1.session_token,
            &p1.csrf_token,
            json!({ "name": "Hijacked" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "DELETE",
            &format!("/api/v1/teams/{team2_id}"),
            &p1.session_token,
            &p1.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "DELETE",
            &format!("/api/v1/teams/{team2_id}/members/{}", p4.user.id),
            &p1.session_token,
            &p1.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Cross-team kick of non-member -> 404.
    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "DELETE",
            &format!("/api/v1/teams/{team2_id}/members/{}", p1.user.id),
            &p4.session_token,
            &p4.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Unauthenticated (401) and missing CSRF (403).
    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/teams/me")
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let req = Request::builder()
        .method("GET")
        .uri("/api/v1/admin/teams")
        .body(Body::empty())
        .unwrap();
    let (status, _, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/teams")
        .header(header::CONTENT_TYPE, "application/json")
        .header(
            header::COOKIE,
            format!("hackathon_session={}", p1.session_token),
        )
        .header("origin", "http://localhost:5173")
        .body(Body::from(r#"{"name":"No CSRF"}"#))
        .unwrap();
    let (status, _, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Self-kick -> 422.
    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "DELETE",
            &format!("/api/v1/teams/{team2_id}/members/{}", p4.user.id),
            &p4.session_token,
            &p4.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Non-participants blocked from /api/v1/teams* -> 403.
    for token in [
        &oc_fx.session_token,
        &sponsor_fx.session_token,
        &admin_fx.session_token,
    ] {
        let (status, _, _) = common::send(app.clone(), authed_get("/api/v1/teams/me", token)).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }

    // Unknown field -> 400; NUL/whitespace -> 422; oversized body -> 413.
    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams",
            &p1.session_token,
            &p1.csrf_token,
            json!({ "name": "Ok", "leaderId": p1.user.id }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    for bad_name in ["   ", "Bad\u{0000}Name"] {
        let (status, _, _) = common::send(
            app.clone(),
            authed_json(
                "POST",
                "/api/v1/teams",
                &p1.session_token,
                &p1.csrf_token,
                json!({ "name": bad_name }),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    let big_json = vec![b'a'; 64 * 1024 + 1];
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/teams")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::CONTENT_LENGTH, big_json.len())
        .body(Body::from(big_json))
        .unwrap();
    let (status, _, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);

    let big_empty = vec![b'a'; 4 * 1024 + 1];
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/teams/leave")
        .header(header::CONTENT_LENGTH, big_empty.len())
        .body(Body::from(big_empty))
        .unwrap();
    let (status, _, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);

    // 6. After event end_at: writes fail 403, reads (GET /me & GET /admin/teams) still work 200.
    event_guard.update_window(&db, -10, -1, 4, 6).await;

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams",
            &p1.session_token,
            &p1.csrf_token,
            json!({ "name": "Too Late" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "DELETE",
            &format!("/api/v1/teams/{team2_id}"),
            &p4.session_token,
            &p4.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    for req in [
        authed_json(
            "POST",
            "/api/v1/teams/join",
            &p1.session_token,
            &p1.csrf_token,
            json!({ "joinCode": "AAAAAAAA" }),
        ),
        authed_empty(
            "POST",
            "/api/v1/teams/leave",
            &p4.session_token,
            &p4.csrf_token,
        ),
        authed_json(
            "PATCH",
            &format!("/api/v1/teams/{team2_id}"),
            &p4.session_token,
            &p4.csrf_token,
            json!({ "name": "Too Late Patch" }),
        ),
        authed_empty(
            "DELETE",
            &format!("/api/v1/teams/{team2_id}/members/{}", p1.user.id),
            &p4.session_token,
            &p4.csrf_token,
        ),
    ] {
        let (status, _, _) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }

    let (status, _, _) = common::send(
        app.clone(),
        authed_get("/api/v1/teams/me", &p4.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _, _) = common::send(
        app.clone(),
        authed_get("/api/v1/admin/teams", &oc_fx.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Re-open window to verify leader DELETE disband works cleanly.
    event_guard.update_window(&db, -1, 24, 4, 6).await;
    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "DELETE",
            &format!("/api/v1/teams/{team2_id}"),
            &p4.session_token,
            &p4.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // Reverse-FK cleanup.
    cleanup_team_ids(&db, &created_team_ids).await;
    p4.cleanup(&db).await;
    p3.cleanup(&db).await;
    p2.cleanup(&db).await;
    p1.cleanup(&db).await;
    sponsor_fx.cleanup(&db).await;
    oc_fx.cleanup(&db).await;
    event_guard.restore(&db).await;
    admin_fx.cleanup(&db).await;
}

#[tokio::test]
async fn teams_concurrent_join_respects_max_team_size() {
    let (db, config) = common::setup_test_db().await;
    let event_guard = EventWindowGuard::set_window(&db, &config.database_url, -1, 24, 1, 2).await;

    let leader = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let j1 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let j2 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let j3 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let j4 = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));

    let team_name = format!("CapRace {}", &Uuid::new_v4().to_string()[..8]);
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams",
            &leader.session_token,
            &leader.csrf_token,
            json!({ "name": team_name }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let created = common::parse_json(&body);
    let team_id = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();
    let join_code = created["joinCode"].as_str().unwrap().to_string();

    // 1/2 slots filled; fire 4 concurrent joins against the real DB row lock.
    let (r1, r2, r3, r4) = tokio::join!(
        common::send(
            app.clone(),
            authed_json(
                "POST",
                "/api/v1/teams/join",
                &j1.session_token,
                &j1.csrf_token,
                json!({ "joinCode": join_code }),
            ),
        ),
        common::send(
            app.clone(),
            authed_json(
                "POST",
                "/api/v1/teams/join",
                &j2.session_token,
                &j2.csrf_token,
                json!({ "joinCode": join_code }),
            ),
        ),
        common::send(
            app.clone(),
            authed_json(
                "POST",
                "/api/v1/teams/join",
                &j3.session_token,
                &j3.csrf_token,
                json!({ "joinCode": join_code }),
            ),
        ),
        common::send(
            app.clone(),
            authed_json(
                "POST",
                "/api/v1/teams/join",
                &j4.session_token,
                &j4.csrf_token,
                json!({ "joinCode": join_code }),
            ),
        ),
    );

    let outcomes = [(&j1, r1.0), (&j2, r2.0), (&j3, r3.0), (&j4, r4.0)];
    let ok_count = outcomes
        .iter()
        .filter(|(_, s)| *s == StatusCode::OK)
        .count();
    let conflict_count = outcomes
        .iter()
        .filter(|(_, s)| *s == StatusCode::CONFLICT)
        .count();
    assert_eq!(ok_count, 1, "expected exactly 1 join to succeed");
    assert_eq!(conflict_count, 3, "expected exactly 3 joins to conflict");

    let members = team_members::Entity::find()
        .filter(team_members::Column::TeamId.eq(team_id))
        .all(&db)
        .await
        .unwrap();
    assert_eq!(members.len(), 2);

    for (user_fx, status) in outcomes {
        if status == StatusCode::CONFLICT {
            let orphan = team_members::Entity::find()
                .filter(team_members::Column::UserId.eq(user_fx.user.id))
                .one(&db)
                .await
                .unwrap();
            assert!(
                orphan.is_none(),
                "rejected joiner must have no team_members row"
            );
        }
    }

    cleanup_team_ids(&db, &[team_id]).await;
    j4.cleanup(&db).await;
    j3.cleanup(&db).await;
    j2.cleanup(&db).await;
    j1.cleanup(&db).await;
    leader.cleanup(&db).await;
    event_guard.restore(&db).await;
}

#[tokio::test]
async fn teams_concurrent_create_same_name_and_same_user() {
    let (db, config) = common::setup_test_db().await;
    let event_guard = EventWindowGuard::set_window(&db, &config.database_url, -1, 24, 1, 4).await;

    let p1 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p2 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p3 = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));
    let mut created_team_ids = Vec::new();

    // 1. Same-name race (mixed case + surrounding whitespace).
    let suffix = &Uuid::new_v4().to_string()[..8];
    let name_a = format!("RaceName-{suffix}");
    let name_b = format!("  racename-{suffix}  ");
    let (r1, r2) = tokio::join!(
        common::send(
            app.clone(),
            authed_json(
                "POST",
                "/api/v1/teams",
                &p1.session_token,
                &p1.csrf_token,
                json!({ "name": name_a }),
            ),
        ),
        common::send(
            app.clone(),
            authed_json(
                "POST",
                "/api/v1/teams",
                &p2.session_token,
                &p2.csrf_token,
                json!({ "name": name_b }),
            ),
        ),
    );
    let statuses = [r1.0, r2.0];
    assert_eq!(
        statuses
            .iter()
            .filter(|s| **s == StatusCode::CREATED)
            .count(),
        1
    );
    assert_eq!(
        statuses
            .iter()
            .filter(|s| **s == StatusCode::CONFLICT)
            .count(),
        1
    );
    for (status, _, body) in [r1, r2] {
        if status == StatusCode::CREATED {
            let id = Uuid::parse_str(common::parse_json(&body)["id"].as_str().unwrap()).unwrap();
            created_team_ids.push(id);
            let rows = teams::Entity::find()
                .filter(teams::Column::Id.eq(id))
                .all(&db)
                .await
                .unwrap();
            assert_eq!(rows.len(), 1);
        }
    }

    // 2. Same-user double-create race with distinct names; rejected attempt must roll back.
    let double_a = format!("DoubleA-{suffix}");
    let double_b = format!("DoubleB-{suffix}");
    let (d1, d2) = tokio::join!(
        common::send(
            app.clone(),
            authed_json(
                "POST",
                "/api/v1/teams",
                &p3.session_token,
                &p3.csrf_token,
                json!({ "name": double_a }),
            ),
        ),
        common::send(
            app.clone(),
            authed_json(
                "POST",
                "/api/v1/teams",
                &p3.session_token,
                &p3.csrf_token,
                json!({ "name": double_b }),
            ),
        ),
    );
    let double_statuses = [d1.0, d2.0];
    assert_eq!(
        double_statuses
            .iter()
            .filter(|s| **s == StatusCode::CREATED)
            .count(),
        1
    );
    assert_eq!(
        double_statuses
            .iter()
            .filter(|s| **s == StatusCode::CONFLICT)
            .count(),
        1
    );
    for (status, rejected_name, body) in [(d1.0, &double_a, d1.2), (d2.0, &double_b, d2.2)] {
        if status == StatusCode::CREATED {
            let id = Uuid::parse_str(common::parse_json(&body)["id"].as_str().unwrap()).unwrap();
            created_team_ids.push(id);
        } else {
            let orphan = teams::Entity::find()
                .filter(teams::Column::Name.eq(rejected_name))
                .one(&db)
                .await
                .unwrap();
            assert!(
                orphan.is_none(),
                "rolled-back team creation must leave no orphaned row for {rejected_name}"
            );
        }
    }

    // Safety sweep by leader_id before deleting users.
    let remaining: Vec<Uuid> = teams::Entity::find()
        .filter(teams::Column::LeaderId.is_in([p1.user.id, p2.user.id, p3.user.id]))
        .all(&db)
        .await
        .unwrap()
        .into_iter()
        .map(|t| t.id)
        .collect();
    for id in remaining {
        if !created_team_ids.contains(&id) {
            created_team_ids.push(id);
        }
    }

    cleanup_team_ids(&db, &created_team_ids).await;
    p3.cleanup(&db).await;
    p2.cleanup(&db).await;
    p1.cleanup(&db).await;
    event_guard.restore(&db).await;
}

#[tokio::test]
async fn teams_concurrent_rename_conflict_and_leave_vs_disband() {
    let (db, config) = common::setup_test_db().await;
    let event_guard = EventWindowGuard::set_window(&db, &config.database_url, -1, 24, 1, 4).await;

    let leader1 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let leader2 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let member1 = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));

    let suffix = &Uuid::new_v4().to_string()[..8];
    let (status, _, body1) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams",
            &leader1.session_token,
            &leader1.csrf_token,
            json!({ "name": format!("RenameOne-{suffix}") }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let team1 = common::parse_json(&body1);
    let team1_id = Uuid::parse_str(team1["id"].as_str().unwrap()).unwrap();
    let team1_code = team1["joinCode"].as_str().unwrap().to_string();

    let (status, _, body2) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams",
            &leader2.session_token,
            &leader2.csrf_token,
            json!({ "name": format!("RenameTwo-{suffix}") }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let team2_id = Uuid::parse_str(common::parse_json(&body2)["id"].as_str().unwrap()).unwrap();

    // 1. Concurrent rename conflict to the same case-insensitive name.
    let target_a = format!("SharedTarget-{suffix}");
    let target_b = format!("sharedtarget-{suffix}");
    let (u1, u2) = tokio::join!(
        common::send(
            app.clone(),
            authed_json(
                "PATCH",
                &format!("/api/v1/teams/{team1_id}"),
                &leader1.session_token,
                &leader1.csrf_token,
                json!({ "name": target_a }),
            ),
        ),
        common::send(
            app.clone(),
            authed_json(
                "PATCH",
                &format!("/api/v1/teams/{team2_id}"),
                &leader2.session_token,
                &leader2.csrf_token,
                json!({ "name": target_b }),
            ),
        ),
    );
    let rename_statuses = [u1.0, u2.0];
    assert_eq!(
        rename_statuses
            .iter()
            .filter(|s| **s == StatusCode::OK)
            .count(),
        1
    );
    assert_eq!(
        rename_statuses
            .iter()
            .filter(|s| **s == StatusCode::CONFLICT)
            .count(),
        1
    );

    // 2. Concurrent member leave vs leader disband on team 1.
    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams/join",
            &member1.session_token,
            &member1.csrf_token,
            json!({ "joinCode": team1_code }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (leave_res, disband_res) = tokio::join!(
        common::send(
            app.clone(),
            authed_empty(
                "POST",
                "/api/v1/teams/leave",
                &member1.session_token,
                &member1.csrf_token,
            ),
        ),
        common::send(
            app.clone(),
            authed_empty(
                "DELETE",
                &format!("/api/v1/teams/{team1_id}"),
                &leader1.session_token,
                &leader1.csrf_token,
            ),
        ),
    );
    assert_eq!(disband_res.0, StatusCode::NO_CONTENT);
    assert!(
        matches!(leave_res.0, StatusCode::NO_CONTENT | StatusCode::NOT_FOUND),
        "unexpected concurrent leave status: {}",
        leave_res.0
    );

    assert!(
        teams::Entity::find_by_id(team1_id)
            .one(&db)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        team_members::Entity::find()
            .filter(team_members::Column::TeamId.eq(team1_id))
            .all(&db)
            .await
            .unwrap()
            .is_empty()
    );

    cleanup_team_ids(&db, &[team1_id, team2_id]).await;
    member1.cleanup(&db).await;
    leader2.cleanup(&db).await;
    leader1.cleanup(&db).await;
    event_guard.restore(&db).await;
}

#[tokio::test]
async fn teams_revoked_actor_and_production_error_redaction() {
    let (db, config) = common::setup_test_db().await;
    let event_guard = EventWindowGuard::set_window(&db, &config.database_url, -1, 24, 1, 4).await;

    let revoked_fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let active_fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let prod_app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));
    let dev_app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Development),
    ));

    // 1. Revoking allowlist row mid-session fails closed even with a live session & CSRF token.
    let mut entry: allowlist::ActiveModel = revoked_fx.allowlist.clone().into();
    entry.revoked_at = Set(Some(Utc::now().fixed_offset()));
    allowlist::Entity::update(entry).exec(&db).await.unwrap();

    let (status, _, _) = common::send(
        prod_app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams",
            &revoked_fx.session_token,
            &revoked_fx.csrf_token,
            json!({ "name": format!("Revoked {}", &Uuid::new_v4().to_string()[..8]) }),
        ),
    )
    .await;
    assert!(
        matches!(status, StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN),
        "expected revoked actor to fail closed, got {status}"
    );
    assert!(
        teams::Entity::find()
            .filter(teams::Column::LeaderId.eq(revoked_fx.user.id))
            .one(&db)
            .await
            .unwrap()
            .is_none()
    );

    // 2. Production vs Development unknown-field error redaction.
    let bad_payload = json!({ "name": "Ok", "extra": 1 });
    let (prod_status, _, prod_body) = common::send(
        prod_app,
        authed_json(
            "POST",
            "/api/v1/teams",
            &active_fx.session_token,
            &active_fx.csrf_token,
            bad_payload.clone(),
        ),
    )
    .await;
    let (dev_status, _, dev_body) = common::send(
        dev_app,
        authed_json(
            "POST",
            "/api/v1/teams",
            &active_fx.session_token,
            &active_fx.csrf_token,
            bad_payload,
        ),
    )
    .await;
    assert_eq!(prod_status, StatusCode::BAD_REQUEST);
    assert_eq!(dev_status, StatusCode::BAD_REQUEST);

    let prod_json = common::parse_json(&prod_body);
    let dev_json = common::parse_json(&dev_body);
    assert_eq!(prod_json["error"]["code"], "BAD_REQUEST");
    assert_eq!(dev_json["error"]["code"], "BAD_REQUEST");

    let prod_msg = prod_json["error"]["message"].as_str().unwrap();
    let dev_msg = dev_json["error"]["message"].as_str().unwrap();
    assert!(
        !prod_msg.contains("extra") && !prod_msg.contains("unknown field"),
        "production error leaked parser detail: {prod_msg}"
    );
    assert!(
        dev_msg.contains("extra") || dev_msg.contains("unknown field"),
        "development error should include diagnostic detail: {dev_msg}"
    );

    let created_ids: Vec<Uuid> = teams::Entity::find()
        .filter(teams::Column::LeaderId.is_in([revoked_fx.user.id, active_fx.user.id]))
        .all(&db)
        .await
        .unwrap()
        .into_iter()
        .map(|t| t.id)
        .collect();
    cleanup_team_ids(&db, &created_ids).await;
    active_fx.cleanup(&db).await;
    revoked_fx.cleanup(&db).await;
    event_guard.restore(&db).await;
}
