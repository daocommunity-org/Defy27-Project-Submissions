//! Integration, concurrency, and validation tests for cross-feature hardening guards.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::{Duration, Utc};
use project_submission::models::enums::{PlatformRole, ProjectStatus, TrackKind};
use project_submission::models::{
    event_settings, project_sponsor_applications, projects, team_members, teams, tracks,
};
use project_submission::routes::create_router;
use project_submission::state::AppState;
use project_submission::utils::storage::{MediaKind, sniff_and_validate_media_with_options};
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
    async fn set_open(db: &DatabaseConnection, database_url: &str, min_size: i32) -> Self {
        let mut opts = ConnectOptions::new(database_url.to_string());
        opts.max_connections(1).min_connections(1);
        let lock_conn = Database::connect(opts).await.expect("lock conn");
        lock_conn
            .execute_unprepared(&format!("SELECT pg_advisory_lock({EVENT_LOCK_KEY})"))
            .await
            .expect("acquire event lock");

        let previous = event_settings::Entity::find_by_id(true)
            .one(db)
            .await
            .expect("read event_settings");
        if previous.is_some() {
            event_settings::Entity::delete_by_id(true)
                .exec(db)
                .await
                .expect("clear event_settings");
        }

        let now = Utc::now().fixed_offset();
        event_settings::ActiveModel {
            singleton: Set(true),
            name: Set("Defy '27 Hardening Test".to_string()),
            timezone: Set("Asia/Kolkata".to_string()),
            rules_version: Set("1.0".to_string()),
            rules_markdown: Set(String::new()),
            start_at: Set(now - Duration::hours(1)),
            end_at: Set(now + Duration::hours(6)),
            showcase_release_at: Set(now + Duration::hours(12)),
            min_team_size: Set(min_size),
            max_team_size: Set(6),
            submissions_open: Set(true),
            showcase_open: Set(false),
            created_at: Set(now),
            created_by: Set(None),
            updated_at: Set(now),
            updated_by: Set(None),
        }
        .insert(db)
        .await
        .expect("seed event_settings");

        Self {
            lock_conn,
            previous,
        }
    }

    async fn restore(self, db: &DatabaseConnection) {
        event_settings::Entity::delete_by_id(true)
            .exec(db)
            .await
            .expect("clear event_settings");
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
            .expect("restore event_settings");
        }
        let _ = self
            .lock_conn
            .execute_unprepared(&format!("SELECT pg_advisory_unlock({EVENT_LOCK_KEY})"))
            .await;
    }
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

#[tokio::test]
async fn submitted_team_cannot_shrink_below_min_size_or_disband() {
    let (db, config) = common::setup_test_db().await;
    let guard = EventWindowGuard::set_open(&db, &config.database_url, 2).await;
    let app = create_router(AppState::new(db.clone(), config));

    let tag = Uuid::new_v4().simple().to_string()[..8].to_string();
    let leader = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let m2 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let m3 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let now = Utc::now().fixed_offset();

    let team = teams::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(format!("HardTeam-{tag}")),
        join_code: Set(Uuid::new_v4().simple().to_string()[..10].to_uppercase()),
        leader_id: Set(leader.user.id),
        created_at: Set(now),
        created_by: Set(leader.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    for uid in [leader.user.id, m2.user.id, m3.user.id] {
        team_members::ActiveModel {
            team_id: Set(team.id),
            user_id: Set(uid),
            joined_at: Set(now),
            created_at: Set(now),
            created_by: Set(uid),
            updated_at: Set(now),
            updated_by: Set(None),
        }
        .insert(&db)
        .await
        .unwrap();
    }

    let proj = projects::ActiveModel {
        id: Set(Uuid::new_v4()),
        team_id: Set(team.id),
        slug: Set(format!("hard-proj-{tag}")),
        status: Set(ProjectStatus::Submitted),
        revision: Set(1),
        name: Set(Some(format!("HardProj {tag}"))),
        tagline: Set(Some("Tag".to_string())),
        description: Set(Some("Desc".to_string())),
        how_its_made: Set(Some("Story".to_string())),
        main_track_id: Set(None),
        source_code_url: Set(Some("https://github.com/org/repo".to_string())),
        live_demo_url: Set(None),
        pitch_deck_url: Set(None),
        logo_url: Set(None),
        cover_image_url: Set(None),
        gallery_images: Set(json!([])),
        demo_video_url: Set(None),
        tech_stack: Set(json!({
            "languages": ["Rust"],
            "frameworks": [],
            "web3Tech": [],
            "aiAndMl": [],
            "databasesAndInfra": [],
            "otherTools": []
        })),
        chains: Set(json!(["Base"])),
        deployments: Set(json!([])),
        submitted_at: Set(Some(now)),
        submitted_snapshot: Set(None),
        disqualified_at: Set(None),
        disqualification_reason: Set(None),
        created_at: Set(now),
        created_by: Set(leader.user.id),
        updated_at: Set(now),
        updated_by: Set(Some(leader.user.id)),
    }
    .insert(&db)
    .await
    .unwrap();

    // Parallel leave race from 3 -> 2 with min_team_size = 2: exactly 1 succeeds (204), 1 blocked (409).
    let (r1, r2) = tokio::join!(
        common::send(
            app.clone(),
            authed_empty(
                "POST",
                "/api/v1/teams/leave",
                &m2.session_token,
                &m2.csrf_token
            ),
        ),
        common::send(
            app.clone(),
            authed_empty(
                "POST",
                "/api/v1/teams/leave",
                &m3.session_token,
                &m3.csrf_token
            ),
        ),
    );
    let mut statuses = vec![r1.0, r2.0];
    statuses.sort();
    // After submission, leaving/removing is completely locked even above min_team_size.
    assert_eq!(statuses, vec![StatusCode::CONFLICT, StatusCode::CONFLICT]);

    // Identify the remaining non-leader.
    let remaining_member = if r1.0 == StatusCode::NO_CONTENT {
        &m3
    } else {
        &m2
    };

    // At exactly min_team_size = 2: leave -> 409, kick -> 409, disband -> 409, unknown kick -> 404.
    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "POST",
            "/api/v1/teams/leave",
            &remaining_member.session_token,
            &remaining_member.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "DELETE",
            &format!(
                "/api/v1/teams/{}/members/{}",
                team.id, remaining_member.user.id
            ),
            &leader.session_token,
            &leader.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "DELETE",
            &format!("/api/v1/teams/{}/members/{}", team.id, Uuid::new_v4()),
            &leader.session_token,
            &leader.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "DELETE",
            &format!("/api/v1/teams/{}", team.id),
            &leader.session_token,
            &leader.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Cleanup.
    projects::Entity::delete_by_id(proj.id)
        .exec(&db)
        .await
        .unwrap();
    team_members::Entity::delete_many()
        .filter(team_members::Column::TeamId.eq(team.id))
        .exec(&db)
        .await
        .unwrap();
    teams::Entity::delete_by_id(team.id)
        .exec(&db)
        .await
        .unwrap();
    m3.cleanup(&db).await;
    m2.cleanup(&db).await;
    leader.cleanup(&db).await;
    guard.restore(&db).await;
}

#[tokio::test]
async fn submitted_track_guards_block_delete_and_kind_or_sponsor_changes() {
    let (db, config) = common::setup_test_db().await;
    let app = create_router(AppState::new(db.clone(), config.clone()));

    let tag = Uuid::new_v4().simple().to_string()[..8].to_string();
    let admin = common::TestAdminSession::create(&db, &config.database_url).await;
    let sp_a = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let sp_b = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let owner = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let now = Utc::now().fixed_offset();

    let sp_a_id = sp_a.sponsor.as_ref().unwrap().id;
    let sp_b_id = sp_b.sponsor.as_ref().unwrap().id;

    let main_track = tracks::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(format!("GuardMain-{tag}")),
        kind: Set(TrackKind::Main),
        sponsor_id: Set(None),
        description: Set(None),
        qualification_requirements: Set(serde_json::json!([])),
        extra_points: Set(serde_json::json!([])),
        resources: Set(serde_json::json!([])),
        display_order: Set(0),
        created_at: Set(now),
        created_by: Set(admin.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    let sponsor_track = tracks::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(format!("GuardSponsor-{tag}")),
        kind: Set(TrackKind::Sponsor),
        sponsor_id: Set(Some(sp_a_id)),
        description: Set(None),
        qualification_requirements: Set(serde_json::json!([])),
        extra_points: Set(serde_json::json!([])),
        resources: Set(serde_json::json!([])),
        display_order: Set(1),
        created_at: Set(now),
        created_by: Set(admin.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    let team = teams::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(format!("TrackGuardTeam-{tag}")),
        join_code: Set(Uuid::new_v4().simple().to_string()[..10].to_uppercase()),
        leader_id: Set(owner.user.id),
        created_at: Set(now),
        created_by: Set(owner.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    let proj = projects::ActiveModel {
        id: Set(Uuid::new_v4()),
        team_id: Set(team.id),
        slug: Set(format!("track-guard-proj-{tag}")),
        status: Set(ProjectStatus::Submitted),
        revision: Set(1),
        name: Set(Some(format!("TrackGuard {tag}"))),
        tagline: Set(Some("Tag".to_string())),
        description: Set(Some("Desc".to_string())),
        how_its_made: Set(Some("Story".to_string())),
        main_track_id: Set(Some(main_track.id)),
        source_code_url: Set(Some("https://github.com/org/repo".to_string())),
        live_demo_url: Set(None),
        pitch_deck_url: Set(None),
        logo_url: Set(None),
        cover_image_url: Set(None),
        gallery_images: Set(json!([])),
        demo_video_url: Set(None),
        tech_stack: Set(json!({
            "languages": ["Rust"],
            "frameworks": [],
            "web3Tech": [],
            "aiAndMl": [],
            "databasesAndInfra": [],
            "otherTools": []
        })),
        chains: Set(json!(["Base"])),
        deployments: Set(json!([])),
        submitted_at: Set(Some(now)),
        submitted_snapshot: Set(None),
        disqualified_at: Set(None),
        disqualification_reason: Set(None),
        created_at: Set(now),
        created_by: Set(owner.user.id),
        updated_at: Set(now),
        updated_by: Set(Some(owner.user.id)),
    }
    .insert(&db)
    .await
    .unwrap();

    project_sponsor_applications::ActiveModel {
        id: Set(Uuid::new_v4()),
        project_id: Set(proj.id),
        track_id: Set(sponsor_track.id),
        integration_explanation: Set(Some("Pitch".to_string())),
        code_reference_urls: Set(json!(["https://github.com/org/repo/blob/main/a.rs"])),
        feedback_rating: Set(Some(8)),
        feedback_comment: Set(Some("Nice!".to_string())),
        created_at: Set(now),
        created_by: Set(owner.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    // MAIN track: DELETE -> 409, flip to SPONSOR -> 409, rename -> 200.
    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "DELETE",
            &format!("/api/v1/admin/tracks/{}", main_track.id),
            &admin.session_token,
            &admin.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/admin/tracks/{}", main_track.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "kind": "SPONSOR", "sponsorId": sp_a_id }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/admin/tracks/{}", main_track.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "name": format!("GuardMainRenamed-{tag}") }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // SPONSOR track: DELETE -> 409, flip to MAIN -> 409, swap sponsor -> 409, rename -> 200.
    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "DELETE",
            &format!("/api/v1/admin/tracks/{}", sponsor_track.id),
            &admin.session_token,
            &admin.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/admin/tracks/{}", sponsor_track.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "kind": "MAIN", "sponsorId": null }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/admin/tracks/{}", sponsor_track.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "sponsorId": sp_b_id }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/admin/tracks/{}", sponsor_track.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "name": format!("GuardSponsorRenamed-{tag}") }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Cleanup.
    project_sponsor_applications::Entity::delete_many()
        .filter(project_sponsor_applications::Column::ProjectId.eq(proj.id))
        .exec(&db)
        .await
        .unwrap();
    projects::Entity::delete_by_id(proj.id)
        .exec(&db)
        .await
        .unwrap();
    teams::Entity::delete_by_id(team.id)
        .exec(&db)
        .await
        .unwrap();
    tracks::Entity::delete_many()
        .filter(tracks::Column::Id.is_in([main_track.id, sponsor_track.id]))
        .exec(&db)
        .await
        .unwrap();
    owner.cleanup(&db).await;
    sp_b.cleanup(&db).await;
    sp_a.cleanup(&db).await;
    admin.cleanup(&db).await;
}

#[test]
fn webp_only_image_mode_accepts_webp_and_rejects_png_and_jpeg() {
    let mut png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR".to_vec();
    png.extend_from_slice(&[0u8; 16]);
    let jpeg = b"\xFF\xD8\xFF\xE0\x00\x10JFIF\x00\x01\xFF\xD9".to_vec();
    let webp = b"RIFF\x12\x00\x00\x00WEBPVP8 \x06\x00\x00\x00\x00\x00\x00\x00\x00\x00".to_vec();
    let bad_webp = b"RIFF\x00\x00\x00\x00WEBPVP8 ".to_vec();

    // Default mode accepts all three valid formats and rejects forged/truncated WebP.
    assert!(sniff_and_validate_media_with_options(png.clone(), MediaKind::Image, false).is_ok());
    assert!(sniff_and_validate_media_with_options(jpeg.clone(), MediaKind::Image, false).is_ok());
    assert!(sniff_and_validate_media_with_options(webp.clone(), MediaKind::Image, false).is_ok());
    assert!(sniff_and_validate_media_with_options(bad_webp, MediaKind::Image, false).is_err());

    // WebP-only mode accepts WebP and rejects PNG & JPEG.
    let ok = sniff_and_validate_media_with_options(webp, MediaKind::Image, true).unwrap();
    assert_eq!(ok.mime_type, "image/webp");
    assert_eq!(ok.extension, "webp");
    assert!(sniff_and_validate_media_with_options(png, MediaKind::Image, true).is_err());
    assert!(sniff_and_validate_media_with_options(jpeg, MediaKind::Image, true).is_err());
}
