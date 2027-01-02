//! Integration, isolation, and security tests for the Sponsor Portal (`/api/v1/sponsor/*`).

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

struct EventWindowGuard {
    lock_conn: DatabaseConnection,
    previous: Option<event_settings::Model>,
}

impl EventWindowGuard {
    async fn set_before_end_and_showcase(db: &DatabaseConnection, database_url: &str) -> Self {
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
            name: Set("Defy '27 Sponsor Test".to_string()),
            timezone: Set("Asia/Kolkata".to_string()),
            rules_version: Set("1.0".to_string()),
            rules_markdown: Set(String::new()),
            start_at: Set(now - Duration::hours(2)),
            end_at: Set(now + Duration::hours(6)),
            showcase_release_at: Set(now + Duration::hours(12)),
            min_team_size: Set(1),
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

fn authed_get(uri: &str, session_token: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .header(header::COOKIE, format!("hackathon_session={session_token}"))
        .body(Body::empty())
        .unwrap()
}

async fn insert_track(
    db: &DatabaseConnection,
    name: String,
    kind: TrackKind,
    sponsor_id: Option<Uuid>,
    created_by: Uuid,
) -> tracks::Model {
    let now = Utc::now().fixed_offset();
    tracks::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(name),
        kind: Set(kind),
        sponsor_id: Set(sponsor_id),
        description: Set(Some("Track description".to_string())),
        qualification_requirements: Set(serde_json::json!([])),
        extra_points: Set(serde_json::json!([])),
        resources: Set(serde_json::json!([])),
        display_order: Set(0),
        created_at: Set(now),
        created_by: Set(created_by),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(db)
    .await
    .expect("insert track")
}

async fn insert_team_with_member(
    db: &DatabaseConnection,
    name: String,
    leader_id: Uuid,
) -> teams::Model {
    let now = Utc::now().fixed_offset();
    let code = Uuid::new_v4().simple().to_string()[..10].to_uppercase();
    let team = teams::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(name),
        join_code: Set(code),
        leader_id: Set(leader_id),
        created_at: Set(now),
        created_by: Set(leader_id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(db)
    .await
    .expect("insert team");

    team_members::ActiveModel {
        team_id: Set(team.id),
        user_id: Set(leader_id),
        joined_at: Set(now),
        created_at: Set(now),
        created_by: Set(leader_id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(db)
    .await
    .expect("insert team_member");

    team
}

#[allow(clippy::too_many_arguments)]
async fn insert_project(
    db: &DatabaseConnection,
    team_id: Uuid,
    created_by: Uuid,
    slug: String,
    name: String,
    status: ProjectStatus,
    main_track_id: Uuid,
    chains: Vec<&str>,
) -> projects::Model {
    let now = Utc::now().fixed_offset();
    let submitted_at = if status == ProjectStatus::Draft {
        None
    } else {
        Some(now)
    };
    let (disqualified_at, disqualification_reason) = if status == ProjectStatus::Disqualified {
        (Some(now), Some("Rule violation".to_string()))
    } else {
        (None, None)
    };

    projects::ActiveModel {
        id: Set(Uuid::new_v4()),
        team_id: Set(team_id),
        slug: Set(slug),
        status: Set(status),
        revision: Set(1),
        name: Set(Some(name)),
        tagline: Set(Some("Decentralized protocol".to_string())),
        description: Set(Some("Full project description".to_string())),
        how_its_made: Set(Some("Built with Rust and Solidity".to_string())),
        main_track_id: Set(Some(main_track_id)),
        source_code_url: Set(Some("https://github.com/org/repo".to_string())),
        live_demo_url: Set(Some("https://demo.example.com".to_string())),
        pitch_deck_url: Set(Some("https://drive.google.com/file/d/abc/view".to_string())),
        logo_url: Set(Some("https://cdn.example.com/logo.webp".to_string())),
        cover_image_url: Set(Some("https://cdn.example.com/cover.webp".to_string())),
        gallery_images: Set(json!([])),
        demo_video_url: Set(Some("https://www.youtube.com/watch?v=dQw4w9WgXcQ".to_string())),
        tech_stack: Set(json!({
            "languages": ["Rust"],
            "frameworks": ["Axum"],
            "web3Tech": ["Alloy"],
            "aiAndMl": [],
            "databasesAndInfra": ["PostgreSQL"],
            "otherTools": []
        })),
        chains: Set(json!(chains)),
        deployments: Set(json!([{
            "contractName": "Vault",
            "contractAddress": "0x000000000000000000000000000000000000dead",
            "chain": "Base",
            "network": "TESTNET",
            "explorerUrl": "https://sepolia.basescan.org/address/0x000000000000000000000000000000000000dead"
        }])),
        submitted_at: Set(submitted_at),
        submitted_snapshot: Set(None),
        disqualified_at: Set(disqualified_at),
        disqualification_reason: Set(disqualification_reason),
        created_at: Set(now),
        created_by: Set(created_by),
        updated_at: Set(now),
        updated_by: Set(Some(created_by)),
    }
    .insert(db)
    .await
    .expect("insert project")
}

#[allow(clippy::too_many_arguments)]
async fn insert_sponsor_app(
    db: &DatabaseConnection,
    project_id: Uuid,
    track_id: Uuid,
    created_by: Uuid,
    explanation: &str,
    code_url: &str,
    rating: i16,
    comment: &str,
) -> project_sponsor_applications::Model {
    let now = Utc::now().fixed_offset();
    project_sponsor_applications::ActiveModel {
        id: Set(Uuid::new_v4()),
        project_id: Set(project_id),
        track_id: Set(track_id),
        integration_explanation: Set(Some(explanation.to_string())),
        code_reference_urls: Set(json!([code_url])),
        feedback_rating: Set(Some(rating)),
        feedback_comment: Set(Some(comment.to_string())),
        created_at: Set(now),
        created_by: Set(created_by),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(db)
    .await
    .expect("insert sponsor app")
}

#[tokio::test]
async fn sponsor_sees_all_submitted_projects_but_only_own_org_applications_and_feedback() {
    let (db, config) = common::setup_test_db().await;
    let _event_guard =
        EventWindowGuard::set_before_end_and_showcase(&db, &config.database_url).await;
    let app = create_router(AppState::new(db.clone(), config.clone()));

    let tag = Uuid::new_v4().simple().to_string()[..8].to_string();
    let sponsor_a = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let sponsor_b = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let p1_user = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p2_user = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p3_user = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p4_user = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p5_user = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let main_track = insert_track(
        &db,
        format!("Main-{tag}"),
        TrackKind::Main,
        None,
        p1_user.user.id,
    )
    .await;
    let track_a = insert_track(
        &db,
        format!("SponsorA-{tag}"),
        TrackKind::Sponsor,
        Some(sponsor_a.sponsor.as_ref().unwrap().id),
        sponsor_a.user.id,
    )
    .await;
    let track_b = insert_track(
        &db,
        format!("SponsorB-{tag}"),
        TrackKind::Sponsor,
        Some(sponsor_b.sponsor.as_ref().unwrap().id),
        sponsor_b.user.id,
    )
    .await;

    let team_both = insert_team_with_member(&db, format!("TeamBoth-{tag}"), p1_user.user.id).await;
    let team_only_b =
        insert_team_with_member(&db, format!("TeamOnlyB-{tag}"), p2_user.user.id).await;
    let team_none = insert_team_with_member(&db, format!("TeamNone-{tag}"), p3_user.user.id).await;
    let team_draft =
        insert_team_with_member(&db, format!("TeamDraft-{tag}"), p4_user.user.id).await;
    let team_dq = insert_team_with_member(&db, format!("TeamDQ-{tag}"), p5_user.user.id).await;

    let proj_both = insert_project(
        &db,
        team_both.id,
        p1_user.user.id,
        format!("both-{tag}"),
        format!("ProjBoth {tag}"),
        ProjectStatus::Submitted,
        main_track.id,
        vec!["Base", "Solana"],
    )
    .await;
    let proj_only_b = insert_project(
        &db,
        team_only_b.id,
        p2_user.user.id,
        format!("only-b-{tag}"),
        format!("ProjOnlyB {tag}"),
        ProjectStatus::Submitted,
        main_track.id,
        vec!["Ethereum"],
    )
    .await;
    let proj_none = insert_project(
        &db,
        team_none.id,
        p3_user.user.id,
        format!("none-{tag}"),
        format!("ProjNone {tag}"),
        ProjectStatus::Submitted,
        main_track.id,
        vec!["Base"],
    )
    .await;
    let proj_draft = insert_project(
        &db,
        team_draft.id,
        p4_user.user.id,
        format!("draft-{tag}"),
        format!("ProjDraft {tag}"),
        ProjectStatus::Draft,
        main_track.id,
        vec!["Base"],
    )
    .await;
    let proj_dq = insert_project(
        &db,
        team_dq.id,
        p5_user.user.id,
        format!("dq-{tag}"),
        format!("ProjDQ {tag}"),
        ProjectStatus::Disqualified,
        main_track.id,
        vec!["Base"],
    )
    .await;

    let secret_a_comment = format!("SECRET_FOR_A_{tag}");
    let secret_b_comment = format!("SECRET_FOR_B_{tag}");
    let secret_a_explain = format!("EXPLAIN_A_{tag}");
    let secret_b_explain = format!("EXPLAIN_B_{tag}");

    insert_sponsor_app(
        &db,
        proj_both.id,
        track_a.id,
        p1_user.user.id,
        &secret_a_explain,
        "https://github.com/org/repo/blob/main/a.rs",
        9,
        &secret_a_comment,
    )
    .await;
    insert_sponsor_app(
        &db,
        proj_both.id,
        track_b.id,
        p1_user.user.id,
        &secret_b_explain,
        "https://github.com/org/repo/blob/main/b.rs",
        3,
        &secret_b_comment,
    )
    .await;
    insert_sponsor_app(
        &db,
        proj_only_b.id,
        track_b.id,
        p2_user.user.id,
        "Only B integration",
        "https://github.com/org/repo/blob/main/onlyb.rs",
        4,
        "ONLY_B_COMMENT",
    )
    .await;

    // 1. Sponsor A lists projects matching `q={tag}` -> sees ALL 3 SUBMITTED (before endAt & showcaseReleaseAt).
    let (status, headers, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/sponsor/projects?q={tag}&limit=25"),
            &sponsor_a.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(
        headers
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    assert!(!body.contains(&secret_b_comment));
    assert!(!body.contains(&secret_b_explain));
    assert!(!body.contains("blob/main/b.rs"));
    assert!(!body.contains("onlyb.rs"));
    assert!(!body.contains(&track_b.id.to_string()));
    assert!(!body.contains(&sponsor_b.sponsor.as_ref().unwrap().id.to_string()));
    assert!(!body.contains(&track_b.name));
    assert!(!body.contains("ONLY_B_COMMENT"));
    assert!(!body.contains(&p1_user.user.email));

    let json = common::parse_json(&body);
    let items = json["items"].as_array().unwrap();
    assert_eq!(items.len(), 3);

    let both_item = items
        .iter()
        .find(|i| i["id"] == proj_both.id.to_string())
        .expect("proj_both visible");
    assert_eq!(both_item["appliedToUs"], true);
    let apps = both_item["mySponsorApplications"].as_array().unwrap();
    assert_eq!(apps.len(), 1);
    assert_eq!(apps[0]["feedbackComment"], secret_a_comment);
    assert_eq!(apps[0]["feedbackRating"], 9);

    let only_b_item = items
        .iter()
        .find(|i| i["id"] == proj_only_b.id.to_string())
        .expect("proj_only_b visible to sponsor A");
    assert_eq!(only_b_item["appliedToUs"], false);
    assert_eq!(
        only_b_item["mySponsorApplications"]
            .as_array()
            .unwrap()
            .len(),
        0
    );

    let none_item = items
        .iter()
        .find(|i| i["id"] == proj_none.id.to_string())
        .expect("proj_none visible to sponsor A");
    assert_eq!(none_item["appliedToUs"], false);

    // 2. Detail view for Sponsor A on proj_both shows ONLY A's app and NO emails.
    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/sponsor/projects/{}", proj_both.id),
            &sponsor_a.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert!(!body.contains(&secret_b_comment));
    assert!(!body.contains(&secret_b_explain));
    assert!(!body.contains(&p1_user.user.email));
    let detail = common::parse_json(&body);
    assert_eq!(detail["appliedToUs"], true);
    assert_eq!(detail["mySponsorApplications"].as_array().unwrap().len(), 1);
    assert_eq!(
        detail["mySponsorApplications"][0]["feedbackComment"],
        secret_a_comment
    );
    assert!(detail["members"][0].get("email").is_none());

    // 3. Detail view for Sponsor B on proj_both shows ONLY B's app.
    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/sponsor/projects/{}", proj_both.id),
            &sponsor_b.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert!(!body.contains(&secret_a_comment));
    assert!(!body.contains(&secret_a_explain));
    let detail_b = common::parse_json(&body);
    assert_eq!(
        detail_b["mySponsorApplications"].as_array().unwrap().len(),
        1
    );
    assert_eq!(
        detail_b["mySponsorApplications"][0]["feedbackComment"],
        secret_b_comment
    );

    // 4. Filter appliedToUs=true / appliedToUs=false / chain / own trackId.
    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/sponsor/projects?q={tag}&appliedToUs=true"),
            &sponsor_a.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let applied_only = common::parse_json(&body);
    assert_eq!(applied_only["items"].as_array().unwrap().len(), 1);
    assert_eq!(applied_only["items"][0]["id"], proj_both.id.to_string());

    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/sponsor/projects?q={tag}&appliedToUs=false"),
            &sponsor_a.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        common::parse_json(&body)["items"].as_array().unwrap().len(),
        2
    );

    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/sponsor/projects?q={tag}&chain=ethereum"),
            &sponsor_a.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let eth_only = common::parse_json(&body);
    assert_eq!(eth_only["items"].as_array().unwrap().len(), 1);
    assert_eq!(eth_only["items"][0]["id"], proj_only_b.id.to_string());

    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/sponsor/projects?q={tag}&trackId={}", track_a.id),
            &sponsor_a.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let track_a_only = common::parse_json(&body);
    assert_eq!(track_a_only["items"].as_array().unwrap().len(), 1);
    assert_eq!(track_a_only["items"][0]["id"], proj_both.id.to_string());

    // 5. Cross-sponsor, MAIN, and nonexistent trackId filters all return 403.
    for bad_track_id in [track_b.id, main_track.id, Uuid::new_v4()] {
        let (status, _, _) = common::send(
            app.clone(),
            authed_get(
                &format!("/api/v1/sponsor/projects?trackId={bad_track_id}"),
                &sponsor_a.session_token,
            ),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
    }

    // 6. DRAFT & DISQUALIFIED return 404.
    let (status, _, _) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/sponsor/projects/{}", proj_draft.id),
            &sponsor_a.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _, _) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/sponsor/projects/{}", proj_dq.id),
            &sponsor_a.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // 7. RBAC: unauthenticated 401, PARTICIPANT/OC 403 (and ADMIN 403 checked below).
    let (status, _, _) = common::send(
        app.clone(),
        Request::builder()
            .method("GET")
            .uri("/api/v1/sponsor/projects")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _, _) = common::send(
        app.clone(),
        authed_get("/api/v1/sponsor/projects", &p1_user.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // NUL byte & invalid pagination rejected with 422.
    let (status, _, _) = common::send(
        app.clone(),
        authed_get(
            "/api/v1/sponsor/projects?q=abc%00def",
            &sponsor_a.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _, _) = common::send(
        app.clone(),
        authed_get(
            "/api/v1/sponsor/projects?limit=101",
            &sponsor_a.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // LIKE wildcard escaping: literal '%' matches nothing (not everything).
    let (status, _, body) = common::send(
        app.clone(),
        authed_get("/api/v1/sponsor/projects?q=%25", &sponsor_a.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        common::parse_json(&body)["items"].as_array().unwrap().len(),
        0
    );

    let admin_user = common::TestAdminSession::create(&db, &config.database_url).await;
    let (status, _, _) = common::send(
        app.clone(),
        authed_get("/api/v1/sponsor/projects", &admin_user.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    admin_user.cleanup(&db).await;

    let oc_user = common::TestUserSession::create(&db, PlatformRole::Oc).await;
    let (status, _, _) = common::send(
        app.clone(),
        authed_get("/api/v1/sponsor/projects", &oc_user.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Cleanup in reverse FK order.
    project_awards::Entity::delete_many()
        .filter(project_awards::Column::ProjectId.is_in([
            proj_both.id,
            proj_only_b.id,
            proj_none.id,
            proj_draft.id,
            proj_dq.id,
        ]))
        .exec(&db)
        .await
        .unwrap();
    project_sponsor_applications::Entity::delete_many()
        .filter(project_sponsor_applications::Column::ProjectId.is_in([
            proj_both.id,
            proj_only_b.id,
            proj_none.id,
            proj_draft.id,
            proj_dq.id,
        ]))
        .exec(&db)
        .await
        .unwrap();
    projects::Entity::delete_many()
        .filter(projects::Column::Id.is_in([
            proj_both.id,
            proj_only_b.id,
            proj_none.id,
            proj_draft.id,
            proj_dq.id,
        ]))
        .exec(&db)
        .await
        .unwrap();
    for tid in [
        team_both.id,
        team_only_b.id,
        team_none.id,
        team_draft.id,
        team_dq.id,
    ] {
        team_members::Entity::delete_many()
            .filter(team_members::Column::TeamId.eq(tid))
            .exec(&db)
            .await
            .unwrap();
        teams::Entity::delete_by_id(tid).exec(&db).await.unwrap();
    }
    track_prizes::Entity::delete_many()
        .filter(track_prizes::Column::TrackId.is_in([main_track.id, track_a.id, track_b.id]))
        .exec(&db)
        .await
        .unwrap();
    tracks::Entity::delete_many()
        .filter(tracks::Column::Id.is_in([main_track.id, track_a.id, track_b.id]))
        .exec(&db)
        .await
        .unwrap();
    oc_user.cleanup(&db).await;
    p5_user.cleanup(&db).await;
    p4_user.cleanup(&db).await;
    p3_user.cleanup(&db).await;
    p2_user.cleanup(&db).await;
    p1_user.cleanup(&db).await;
    sponsor_b.cleanup(&db).await;
    sponsor_a.cleanup(&db).await;
    _event_guard.restore(&db).await;
}
