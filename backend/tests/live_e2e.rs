//! Real-time end-to-end tests over a real TCP socket (`127.0.0.1:0`) using `reqwest`
//! against real PostgreSQL and (when `S3_*` env vars are set) real S3/R2-compatible storage.

mod common;

use chrono::{Duration, Utc};
use project_submission::config::AppEnv;
use project_submission::models::{allowlist, audit_logs, event_settings, sponsors};
use project_submission::routes::create_router;
use project_submission::state::AppState;
use reqwest::multipart::{Form, Part};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectOptions, ConnectionTrait, Database, DatabaseConnection,
    EntityTrait, QueryFilter, Set,
};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use uuid::Uuid;

const EVENT_LOCK_KEY: i64 = 727_004;
const VALID_PNG: &[u8] = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc4\x89";
const VALID_MP4: &[u8] = b"\x00\x00\x00\x18ftypisom\x00\x00\x02\x00isomiso2avc1mp41";

struct EventGuard {
    lock_conn: DatabaseConnection,
    previous: Option<event_settings::Model>,
}

impl EventGuard {
    async fn acquire(db: &DatabaseConnection, database_url: &str) -> Self {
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
        Self {
            lock_conn,
            previous,
        }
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

#[tokio::test]
async fn live_tcp_e2e_covers_all_v1_endpoints_and_r2_media_uploads() {
    let (db, _) = common::setup_test_db().await;
    let cfg = common::test_config_with_env(AppEnv::Production);
    let database_url = cfg.database_url.clone();
    let event_guard = EventGuard::acquire(&db, &database_url).await;
    let admin_fx = common::TestAdminSession::create(&db, &database_url).await;

    let state = AppState::new(db.clone(), cfg);
    let storage = state.storage.clone();
    if let Some(ref s) = storage {
        s.ensure_bucket_exists()
            .await
            .expect("S3/MinIO bucket setup failed");
    }

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("failed to bind ephemeral port");
    let addr = listener.local_addr().unwrap();
    let base_url = format!("http://{addr}");
    let app = create_router(state);

    let server = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let client = reqwest::Client::new();
    let cookie = format!("hackathon_session={}", admin_fx.session_token);
    let origin = "http://localhost:5173";

    // 1. Root & Health over real TCP.
    let resp = client.get(format!("{base_url}/")).send().await.unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(resp.text().await.unwrap(), "Root Handler");

    let resp = client
        .get(format!("{base_url}/api/v1/health"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let health: Value = resp.json().await.unwrap();
    assert_eq!(health["status"], "ok");
    assert_eq!(health["database"], "connected");

    // 2. Auth /me & CSRF rotation over real TCP.
    let me: Value = client
        .get(format!("{base_url}/api/v1/auth/me"))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(me["role"], "ADMIN");

    let csrf_resp: Value = client
        .get(format!("{base_url}/api/v1/auth/csrf"))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let csrf_token = csrf_resp["csrfToken"].as_str().unwrap().to_string();

    // 3. Event Settings configure & public read.
    let now = Utc::now().fixed_offset();
    let resp = client
        .patch(format!("{base_url}/api/v1/admin/event"))
        .header("Cookie", &cookie)
        .header("Origin", origin)
        .header("X-CSRF-Token", &csrf_token)
        .json(&json!({
            "startAt": now - Duration::hours(1),
            "endAt": now + Duration::hours(24),
            "showcaseReleaseAt": now + Duration::hours(26),
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    let event: Value = client
        .get(format!("{base_url}/api/v1/event"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(event["phase"], "ACTIVE");
    assert_eq!(event["minTeamSize"], 4);
    assert_eq!(event["maxTeamSize"], 6);
    assert!(event.get("createdBy").is_none());

    // 4. Sponsors create & paginated list.
    let sponsor_name = format!("Live Sponsor {}", Uuid::new_v4());
    let resp = client
        .post(format!("{base_url}/api/v1/admin/sponsors"))
        .header("Cookie", &cookie)
        .header("Origin", origin)
        .header("X-CSRF-Token", &csrf_token)
        .json(&json!({ "name": &sponsor_name }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let sponsor: Value = resp.json().await.unwrap();
    let sponsor_id = Uuid::parse_str(sponsor["id"].as_str().unwrap()).unwrap();

    let list_sponsors: Value = client
        .get(format!("{base_url}/api/v1/admin/sponsors"))
        .query(&[("q", sponsor_name.as_str()), ("page", "1"), ("limit", "10")])
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list_sponsors["items"].as_array().unwrap().len(), 1);

    // 5. Access create & paginated list.
    let invited_email = format!("live-part-{}@example.com", Uuid::new_v4());
    let resp = client
        .post(format!("{base_url}/api/v1/admin/access"))
        .header("Cookie", &cookie)
        .header("Origin", origin)
        .header("X-CSRF-Token", &csrf_token)
        .json(&json!({ "email": &invited_email, "role": "PARTICIPANT" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let created_access: Value = resp.json().await.unwrap();
    let access_id = Uuid::parse_str(created_access["id"].as_str().unwrap()).unwrap();

    let list_access: Value = client
        .get(format!("{base_url}/api/v1/admin/access"))
        .query(&[
            ("q", invited_email.as_str()),
            ("page", "1"),
            ("limit", "10"),
        ])
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(list_access["items"].as_array().unwrap().len(), 1);

    // 6. Real S3/R2-compatible uploads when S3_* env vars are configured.
    let mut uploaded_keys: Vec<String> = Vec::new();
    if let Some(ref s) = storage {
        // Adversarial SVG disguised as PNG must be rejected (422).
        let bad_form = Form::new().part(
            "file",
            Part::bytes(b"<svg><script>alert(1)</script></svg>".to_vec())
                .file_name("fake.png")
                .mime_str("image/png")
                .unwrap(),
        );
        let resp = client
            .post(format!("{base_url}/api/v1/media/images"))
            .header("Cookie", &cookie)
            .header("Origin", origin)
            .header("X-CSRF-Token", &csrf_token)
            .multipart(bad_form)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 422);

        // Valid PNG upload -> 201 -> fetch public URL and verify exact bytes & Content-Type.
        let png_form = Form::new().part(
            "file",
            Part::bytes(VALID_PNG.to_vec())
                .file_name("ignored-name.exe")
                .mime_str("application/octet-stream")
                .unwrap(),
        );
        let resp = client
            .post(format!("{base_url}/api/v1/media/images"))
            .header("Cookie", &cookie)
            .header("Origin", origin)
            .header("X-CSRF-Token", &csrf_token)
            .multipart(png_form)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 201);
        let img_json: Value = resp.json().await.unwrap();
        let img_key = img_json["key"].as_str().unwrap().to_string();
        let img_url = img_json["url"].as_str().unwrap().to_string();
        assert!(img_key.starts_with("images/"));
        assert!(img_key.ends_with(".png"));
        assert_eq!(img_json["contentType"], "image/png");
        uploaded_keys.push(img_key);

        let fetched = client.get(&img_url).send().await.unwrap();
        assert_eq!(fetched.status(), 200);
        assert_eq!(fetched.headers().get("content-type").unwrap(), "image/png");
        assert!(
            fetched
                .headers()
                .get("cache-control")
                .unwrap()
                .to_str()
                .unwrap()
                .contains("immutable")
        );
        assert_eq!(fetched.bytes().await.unwrap().as_ref(), VALID_PNG);

        // Valid MP4 upload -> 201 -> fetch public URL and verify exact bytes & headers.
        let mp4_form = Form::new().part(
            "file",
            Part::bytes(VALID_MP4.to_vec())
                .file_name("demo.mp4")
                .mime_str("video/mp4")
                .unwrap(),
        );
        let resp = client
            .post(format!("{base_url}/api/v1/media/videos"))
            .header("Cookie", &cookie)
            .header("Origin", origin)
            .header("X-CSRF-Token", &csrf_token)
            .multipart(mp4_form)
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 201);
        let vid_json: Value = resp.json().await.unwrap();
        let vid_key = vid_json["key"].as_str().unwrap().to_string();
        let vid_url = vid_json["url"].as_str().unwrap().to_string();
        assert!(vid_key.starts_with("videos/"));
        assert!(vid_key.ends_with(".mp4"));
        assert_eq!(vid_json["contentType"], "video/mp4");
        uploaded_keys.push(vid_key);

        let fetched_vid = client.get(&vid_url).send().await.unwrap();
        assert_eq!(fetched_vid.status(), 200);
        assert_eq!(
            fetched_vid.headers().get("content-type").unwrap(),
            "video/mp4"
        );
        assert!(
            fetched_vid
                .headers()
                .get("cache-control")
                .unwrap()
                .to_str()
                .unwrap()
                .contains("immutable")
        );
        assert_eq!(fetched_vid.bytes().await.unwrap().as_ref(), VALID_MP4);

        for key in uploaded_keys {
            s.delete_object(&key)
                .await
                .expect("failed to delete test object");
        }
    }

    // 7. Logout invalidates session immediately over real TCP.
    let resp = client
        .post(format!("{base_url}/api/v1/auth/logout"))
        .header("Cookie", &cookie)
        .header("Origin", origin)
        .header("X-CSRF-Token", &csrf_token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 204);

    let resp = client
        .get(format!("{base_url}/api/v1/auth/me"))
        .header("Cookie", &cookie)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);

    // Shutdown ephemeral HTTP server and clean up all DB fixtures in reverse FK order.
    server.abort();
    audit_logs::Entity::delete_many()
        .filter(audit_logs::Column::ActorId.eq(admin_fx.user.id))
        .exec(&db)
        .await
        .unwrap();
    allowlist::Entity::delete_by_id(access_id)
        .exec(&db)
        .await
        .unwrap();
    sponsors::Entity::delete_by_id(sponsor_id)
        .exec(&db)
        .await
        .unwrap();
    event_guard.restore(&db).await;
    admin_fx.cleanup(&db).await;
}
