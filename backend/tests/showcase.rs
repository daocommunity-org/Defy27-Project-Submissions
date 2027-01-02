//! Integration, release-gate, and privacy tests for the Public Showcase (`/api/v1/showcase/*`).

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::{Duration, Utc};
use project_submission::models::enums::{PlatformRole, ProjectStatus, TrackKind};
use project_submission::models::{
    event_settings, project_awards, project_sponsor_applications, projects, team_members, teams,
    track_prizes, tracks,
};
use project_submission::routes::create_router;
use project_submission::state::AppState;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectOptions, ConnectionTrait, Database, DatabaseConnection,
    EntityTrait, QueryFilter, Set,
};
use serde_json::json;
use uuid::Uuid;

const EVENT_LOCK_KEY: i64 = 727_004;

struct ShowcaseEventGuard {
    lock_conn: DatabaseConnection,
    previous: Option<event_settings::Model>,
}

impl ShowcaseEventGuard {
    async fn acquire_and_clear(db: &DatabaseConnection, database_url: &str) -> Self {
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

        Self {
            lock_conn,
            previous,
        }
    }

    async fn set_release_offset(&self, db: &DatabaseConnection, release_offset_hours: i64) {
        event_settings::Entity::delete_by_id(true)
            .exec(db)
            .await
            .expect("clear event_settings");
        let now = Utc::now().fixed_offset();
        let release = now + Duration::hours(release_offset_hours);
        event_settings::ActiveModel {
            singleton: Set(true),
            name: Set("Defy '27 Showcase Test".to_string()),
            timezone: Set("Asia/Kolkata".to_string()),
            rules_version: Set("1.0".to_string()),
            rules_markdown: Set(String::new()),
            start_at: Set(release - Duration::hours(24)),
            end_at: Set(release - Duration::hours(2)),
            showcase_release_at: Set(release),
            min_team_size: Set(1),
            max_team_size: Set(6),
            submissions_open: Set(true),
            showcase_open: Set(release_offset_hours <= 0),
            created_at: Set(now),
            created_by: Set(None),
            updated_at: Set(now),
            updated_by: Set(None),
        }
        .insert(db)
        .await
        .expect("insert event_settings");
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

fn public_get(uri: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn showcase_gates_before_release_filters_winners_and_omits_private_fields() {
    let (db, config) = common::setup_test_db().await;
    let event_guard = ShowcaseEventGuard::acquire_and_clear(&db, &config.database_url).await;
    let app = create_router(AppState::new(db.clone(), config.clone()));

    let tag = Uuid::new_v4().simple().to_string()[..8].to_string();
    let sponsor = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let p_win = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p_sub = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p_draft = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p_dq = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let now = Utc::now().fixed_offset();

    let main_track = tracks::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(format!("MainShow-{tag}")),
        kind: Set(TrackKind::Main),
        sponsor_id: Set(None),
        description: Set(Some("Main".to_string())),
        qualification_requirements: Set(serde_json::json!([])),
        extra_points: Set(serde_json::json!([])),
        resources: Set(serde_json::json!([])),
        display_order: Set(0),
        created_at: Set(now),
        created_by: Set(p_win.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    let sponsor_track = tracks::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(format!("SponsorShow-{tag}")),
        kind: Set(TrackKind::Sponsor),
        sponsor_id: Set(Some(sponsor.sponsor.as_ref().unwrap().id)),
        description: Set(Some("Sponsor".to_string())),
        qualification_requirements: Set(serde_json::json!([])),
        extra_points: Set(serde_json::json!([])),
        resources: Set(serde_json::json!([])),
        display_order: Set(1),
        created_at: Set(now),
        created_by: Set(sponsor.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    let prize = track_prizes::ActiveModel {
        id: Set(Uuid::new_v4()),
        track_id: Set(sponsor_track.id),
        prize_name: Set("Grand Winner".to_string()),
        prize: Set("$7,500".to_string()),
        description: Set(None),
        display_order: Set(0),
        created_at: Set(now),
        created_by: Set(sponsor.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    let mut team_ids = Vec::new();
    let mut project_ids = Vec::new();
    let mut make_proj =
        |owner_id: Uuid, suffix: &str, status: ProjectStatus, chain: &str, main_id: Uuid| {
            let team_id = Uuid::new_v4();
            let proj_id = Uuid::new_v4();
            let join_code = Uuid::new_v4().simple().to_string()[..10].to_uppercase();
            team_ids.push(team_id);
            project_ids.push(proj_id);
            (
                teams::ActiveModel {
                    id: Set(team_id),
                    name: Set(format!("ShowTeam-{suffix}-{tag}")),
                    join_code: Set(join_code.clone()),
                    leader_id: Set(owner_id),
                    created_at: Set(now),
                    created_by: Set(owner_id),
                    updated_at: Set(now),
                    updated_by: Set(None),
                },
                team_members::ActiveModel {
                    team_id: Set(team_id),
                    user_id: Set(owner_id),
                    joined_at: Set(now),
                    created_at: Set(now),
                    created_by: Set(owner_id),
                    updated_at: Set(now),
                    updated_by: Set(None),
                },
                projects::ActiveModel {
                    id: Set(proj_id),
                    team_id: Set(team_id),
                    slug: Set(format!("show-{suffix}-{tag}")),
                    status: Set(status),
                    revision: Set(1),
                    name: Set(Some(format!("ShowProj {suffix} {tag}"))),
                    tagline: Set(Some("Public tagline".to_string())),
                    description: Set(Some("Public desc".to_string())),
                    how_its_made: Set(Some("Public story".to_string())),
                    main_track_id: Set(Some(main_id)),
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
                    chains: Set(json!([chain])),
                    deployments: Set(json!([])),
                    submitted_at: Set((status != ProjectStatus::Draft).then_some(now)),
                    submitted_snapshot: Set(None),
                    disqualified_at: Set((status == ProjectStatus::Disqualified).then_some(now)),
                    disqualification_reason: Set((status == ProjectStatus::Disqualified)
                        .then_some("SECRET_DQ_REASON".into())),
                    created_at: Set(now),
                    created_by: Set(owner_id),
                    updated_at: Set(now),
                    updated_by: Set(Some(owner_id)),
                },
                join_code,
            )
        };

    let (t1, tm1, p1, win_join_code) = make_proj(
        p_win.user.id,
        "win",
        ProjectStatus::Submitted,
        "Arbitrum",
        main_track.id,
    );
    let (t2, tm2, p2, _) = make_proj(
        p_sub.user.id,
        "sub",
        ProjectStatus::Submitted,
        "Base",
        main_track.id,
    );
    let (t3, tm3, p3, _) = make_proj(
        p_draft.user.id,
        "drf",
        ProjectStatus::Draft,
        "Base",
        main_track.id,
    );
    let (t4, tm4, p4, _) = make_proj(
        p_dq.user.id,
        "dq",
        ProjectStatus::Disqualified,
        "Base",
        main_track.id,
    );

    for t in [t1, t2, t3, t4] {
        t.insert(&db).await.unwrap();
    }
    for tm in [tm1, tm2, tm3, tm4] {
        tm.insert(&db).await.unwrap();
    }
    let win_proj = p1.insert(&db).await.unwrap();
    let _sub_proj = p2.insert(&db).await.unwrap();
    let draft_proj = p3.insert(&db).await.unwrap();
    let dq_proj = p4.insert(&db).await.unwrap();

    // Attach private sponsor feedback + public winner award to win_proj.
    project_sponsor_applications::ActiveModel {
        id: Set(Uuid::new_v4()),
        project_id: Set(win_proj.id),
        track_id: Set(sponsor_track.id),
        integration_explanation: Set(Some("PRIVATE_INTEGRATION_PITCH".to_string())),
        code_reference_urls: Set(json!(["https://github.com/org/repo/blob/main/priv.rs"])),
        feedback_rating: Set(Some(7)),
        feedback_comment: Set(Some("PRIVATE_FEEDBACK_COMMENT".to_string())),
        created_at: Set(now),
        created_by: Set(p_win.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    project_awards::ActiveModel {
        id: Set(Uuid::new_v4()),
        project_id: Set(win_proj.id),
        prize_id: Set(prize.id),
        created_at: Set(now),
        created_by: Set(p_win.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    // 1. Missing event_settings fails closed with 403.
    let (status, _, _) = common::send(app.clone(), public_get("/api/v1/showcase/projects")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _, _) = common::send(
        app.clone(),
        public_get(&format!("/api/v1/showcase/projects/{}", win_proj.slug)),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // 2. Before showcaseReleaseAt fails closed with 403.
    event_guard.set_release_offset(&db, 4).await;
    let (status, _, _) = common::send(app.clone(), public_get("/api/v1/showcase/projects")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _, _) = common::send(
        app.clone(),
        public_get(&format!("/api/v1/showcase/projects/{}", win_proj.slug)),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // 3. After showcaseReleaseAt: returns ONLY SUBMITTED projects (2 of 4).
    event_guard.set_release_offset(&db, -1).await;
    let (status, headers, body) = common::send(
        app.clone(),
        public_get(&format!("/api/v1/showcase/projects?q={tag}")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(
        headers
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    let list = common::parse_json(&body);
    assert_eq!(list["items"].as_array().unwrap().len(), 2);

    // 4. winnersOnly=true returns only win_proj with its award badge.
    let (status, _, body) = common::send(
        app.clone(),
        public_get(&format!(
            "/api/v1/showcase/projects?q={tag}&winnersOnly=true"
        )),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let winners = common::parse_json(&body);
    assert_eq!(winners["items"].as_array().unwrap().len(), 1);
    assert_eq!(
        winners["items"][0]["awards"][0]["prizeName"],
        "Grand Winner"
    );
    assert_eq!(winners["items"][0]["awards"][0]["prize"], "$7,500");

    // 5. Case-insensitive slug detail view omits all private data and metadata keys.
    let (status, _, body) = common::send(
        app.clone(),
        public_get(&format!(
            "/api/v1/showcase/projects/{}",
            win_proj.slug.to_uppercase()
        )),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert!(!body.contains(&p_win.user.email));
    assert!(!body.contains(&win_join_code));
    assert!(!body.contains("PRIVATE_INTEGRATION_PITCH"));
    assert!(!body.contains("PRIVATE_FEEDBACK_COMMENT"));
    assert!(!body.contains("feedbackRating"));
    assert!(!body.contains("SECRET_DQ_REASON"));

    let detail = common::parse_json(&body);
    assert!(detail["members"][0].get("email").is_none());
    assert!(detail.get("createdBy").is_none());
    assert!(detail.get("updatedBy").is_none());
    assert!(detail.get("disqualifiedAt").is_none());
    assert!(detail.get("disqualificationReason").is_none());
    assert_eq!(detail["awards"].as_array().unwrap().len(), 1);
    assert_eq!(
        detail["awards"][0]["sponsorName"],
        sponsor.sponsor.as_ref().unwrap().name
    );

    // 5b. sponsorTrackId filter matches ONLY awarded projects in that track (never non-winning applicants).
    project_sponsor_applications::ActiveModel {
        id: Set(Uuid::new_v4()),
        project_id: Set(_sub_proj.id),
        track_id: Set(sponsor_track.id),
        integration_explanation: Set(Some("NON_WINNING_PRIVATE_PITCH".to_string())),
        code_reference_urls: Set(json!(["https://github.com/org/repo/blob/main/nw.rs"])),
        feedback_rating: Set(Some(5)),
        feedback_comment: Set(Some("NON_WINNING_COMMENT".to_string())),
        created_at: Set(now),
        created_by: Set(p_sub.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    let (status, _, body) = common::send(
        app.clone(),
        public_get(&format!(
            "/api/v1/showcase/projects?sponsorTrackId={}",
            sponsor_track.id
        )),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let sp_filtered = common::parse_json(&body);
    assert_eq!(sp_filtered["items"].as_array().unwrap().len(), 1);
    assert_eq!(sp_filtered["items"][0]["id"], win_proj.id.to_string());

    // Malformed slugs return 404 safely.
    let (status, _, _) = common::send(
        app.clone(),
        public_get("/api/v1/showcase/projects/bad%00slug"),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let long_slug = "a".repeat(121);
    let (status, _, _) = common::send(
        app.clone(),
        public_get(&format!("/api/v1/showcase/projects/{long_slug}")),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // 6. DRAFT & DISQUALIFIED slugs return 404.
    let (status, _, _) = common::send(
        app.clone(),
        public_get(&format!("/api/v1/showcase/projects/{}", draft_proj.slug)),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = common::send(
        app.clone(),
        public_get(&format!("/api/v1/showcase/projects/{}", dq_proj.slug)),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Cleanup.
    project_awards::Entity::delete_many()
        .filter(project_awards::Column::ProjectId.is_in(project_ids.clone()))
        .exec(&db)
        .await
        .unwrap();
    project_sponsor_applications::Entity::delete_many()
        .filter(project_sponsor_applications::Column::ProjectId.is_in(project_ids.clone()))
        .exec(&db)
        .await
        .unwrap();
    projects::Entity::delete_many()
        .filter(projects::Column::Id.is_in(project_ids))
        .exec(&db)
        .await
        .unwrap();
    for tid in team_ids {
        team_members::Entity::delete_many()
            .filter(team_members::Column::TeamId.eq(tid))
            .exec(&db)
            .await
            .unwrap();
        teams::Entity::delete_by_id(tid).exec(&db).await.unwrap();
    }
    track_prizes::Entity::delete_many()
        .filter(track_prizes::Column::TrackId.is_in([main_track.id, sponsor_track.id]))
        .exec(&db)
        .await
        .unwrap();
    tracks::Entity::delete_many()
        .filter(tracks::Column::Id.is_in([main_track.id, sponsor_track.id]))
        .exec(&db)
        .await
        .unwrap();
    p_dq.cleanup(&db).await;
    p_draft.cleanup(&db).await;
    p_sub.cleanup(&db).await;
    p_win.cleanup(&db).await;
    sponsor.cleanup(&db).await;
    event_guard.restore(&db).await;
}
