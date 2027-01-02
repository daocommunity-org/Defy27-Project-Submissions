//! Integration, concurrency, and adversarial tests for Project Submissions (`/api/v1/projects`).

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::{Duration, Utc};
use project_submission::config::AppEnv;
use project_submission::models::enums::{PlatformRole, ProjectStatus};
use project_submission::models::{
    audit_logs, event_settings, project_sponsor_applications, projects, sponsors, team_members,
    teams, tracks,
};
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
            name: Set("Defy '27 Projects Test".to_string()),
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

fn authed_get(uri: &str, session_token: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .header(header::COOKIE, format!("hackathon_session={session_token}"))
        .body(Body::empty())
        .unwrap()
}

async fn cleanup_all(
    db: &DatabaseConnection,
    project_ids: &[Uuid],
    team_ids: &[Uuid],
    track_ids: &[Uuid],
    sponsor_ids: &[Uuid],
) {
    let mut audit_targets = Vec::new();
    audit_targets.extend_from_slice(project_ids);
    audit_targets.extend_from_slice(team_ids);
    audit_targets.extend_from_slice(track_ids);
    audit_targets.extend_from_slice(sponsor_ids);

    if !audit_targets.is_empty() {
        audit_logs::Entity::delete_many()
            .filter(audit_logs::Column::TargetId.is_in(audit_targets))
            .exec(db)
            .await
            .unwrap();
    }
    if !project_ids.is_empty() {
        project_sponsor_applications::Entity::delete_many()
            .filter(
                project_sponsor_applications::Column::ProjectId.is_in(project_ids.iter().copied()),
            )
            .exec(db)
            .await
            .unwrap();
        projects::Entity::delete_many()
            .filter(projects::Column::Id.is_in(project_ids.iter().copied()))
            .exec(db)
            .await
            .unwrap();
    }
    if !team_ids.is_empty() {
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
    if !track_ids.is_empty() {
        tracks::Entity::delete_many()
            .filter(tracks::Column::Id.is_in(track_ids.iter().copied()))
            .exec(db)
            .await
            .unwrap();
    }
    if !sponsor_ids.is_empty() {
        sponsors::Entity::delete_many()
            .filter(sponsors::Column::Id.is_in(sponsor_ids.iter().copied()))
            .exec(db)
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn projects_multi_step_draft_submit_and_post_submit_edit_lifecycle() {
    let (db, config) = common::setup_test_db().await;
    let event_guard = EventWindowGuard::set_window(&db, &config.database_url, -1, 24, 2, 4).await;

    let admin_fx = common::TestAdminSession::create(&db, &config.database_url).await;
    let p1 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p2 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));

    let suffix = &Uuid::new_v4().to_string()[..8];

    // Seed sponsor + MAIN track + SPONSOR track.
    let (s, _, b) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/sponsors",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": format!("ChainCo {suffix}") }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let sponsor_id = Uuid::parse_str(common::parse_json(&b)["id"].as_str().unwrap()).unwrap();

    let (s, _, b) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": format!("Main DeFi {suffix}"), "kind": "MAIN" }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let main_track_id = Uuid::parse_str(common::parse_json(&b)["id"].as_str().unwrap()).unwrap();

    let (s, _, b) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": format!("ChainCo Bounty {suffix}"), "kind": "SPONSOR", "sponsorId": sponsor_id }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let sponsor_track_id = Uuid::parse_str(common::parse_json(&b)["id"].as_str().unwrap()).unwrap();

    // P1 creates team (size 1 < min 2 initially).
    let (s, _, b) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams",
            &p1.session_token,
            &p1.csrf_token,
            json!({ "name": format!("TeamProj {suffix}") }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let team = common::parse_json(&b);
    let team_id = Uuid::parse_str(team["id"].as_str().unwrap()).unwrap();
    let join_code = team["joinCode"].as_str().unwrap().to_string();

    // 1. Create draft project (revision 0, incomplete).
    let (s, headers, b) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/projects",
            &p1.session_token,
            &p1.csrf_token,
            json!({ "name": "Nexus Protocol" }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(
        headers
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    let draft = common::parse_json(&b);
    let project_id = Uuid::parse_str(draft["id"].as_str().unwrap()).unwrap();
    assert_eq!(draft["status"], "DRAFT");
    assert_eq!(draft["revision"], 0);
    assert_eq!(draft["completion"]["readyToSubmit"], false);
    assert!(
        draft["slug"]
            .as_str()
            .unwrap()
            .starts_with("nexus-protocol-")
    );

    // 2. Multi-step partial saves (Steps 1 -> 5).
    let (s, _, b) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            "/api/v1/projects/me",
            &p1.session_token,
            &p1.csrf_token,
            json!({
                "expectedRevision": 0,
                "tagline": "Autonomous cross-chain liquidity vaults",
                "description": "## Overview\nAutomated cross-chain vaults.",
                "howItsMade": "## Architecture\nBuilt with Foundry & Rust."
            }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(common::parse_json(&b)["revision"], 1);

    let (s, _, b) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            "/api/v1/projects/me",
            &p1.session_token,
            &p1.csrf_token,
            json!({
                "expectedRevision": 1,
                "mainTrackId": main_track_id,
                "sourceCodeUrl": "https://github.com/defy27/nexus-protocol",
                "liveDemoUrl": "https://nexus.example.com",
                "pitchDeckUrl": "https://drive.google.com/file/d/abc123/view?usp=sharing"
            }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(common::parse_json(&b)["revision"], 2);

    let (s, _, b) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            "/api/v1/projects/me",
            &p1.session_token,
            &p1.csrf_token,
            json!({
                "expectedRevision": 2,
                "logoUrl": "https://cdn.example.com/images/logo.webp",
                "coverImageUrl": "https://cdn.example.com/images/cover.webp",
                "galleryImages": [
                    { "url": "https://cdn.example.com/images/s1.webp", "caption": "Vault view" },
                    { "url": "https://cdn.example.com/images/s2.webp", "caption": "Analytics" },
                    { "url": "https://cdn.example.com/images/s3.webp", "caption": "Swap flow" }
                ],
                "demoVideoUrl": "https://youtu.be/dQw4w9WgXcQ"
            }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let step3 = common::parse_json(&b);
    assert_eq!(step3["revision"], 3);
    assert_eq!(
        step3["demoVideoUrl"],
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
    );

    let (s, _, b) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            "/api/v1/projects/me",
            &p1.session_token,
            &p1.csrf_token,
            json!({
                "expectedRevision": 3,
                "techStack": {
                    "languages": ["Solidity", "solidity", "Rust"],
                    "frameworks": ["Foundry", "Next.js"],
                    "web3Tech": ["Chainlink", "The Graph"],
                    "aiAndMl": ["Gemini"],
                    "databasesAndInfra": ["PostgreSQL", "Cloudflare R2"],
                    "otherTools": ["Figma"]
                },
                "chains": ["Base", "base", "Arbitrum"],
                "deployments": [
                    {
                        "contractName": "EscrowVault",
                        "contractAddress": "0x1234567890abcdef1234567890abcdef12345678",
                        "chain": "Base",
                        "network": "TESTNET",
                        "explorerUrl": "https://sepolia.basescan.org/address/0x1234"
                    },
                    {
                        "contractName": "RouterCore",
                        "contractAddress": "0xabcdef1234567890abcdef1234567890abcdef12",
                        "chain": "Arbitrum",
                        "network": "MAINNET"
                    }
                ]
            }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let step4 = common::parse_json(&b);
    assert_eq!(step4["revision"], 4);
    assert_eq!(step4["techStack"]["languages"].as_array().unwrap().len(), 2);
    assert_eq!(step4["chains"].as_array().unwrap().len(), 2);
    assert_eq!(step4["deployments"].as_array().unwrap().len(), 2);

    let (s, _, b) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            "/api/v1/projects/me",
            &p1.session_token,
            &p1.csrf_token,
            json!({
                "expectedRevision": 4,
                "sponsorApplications": [
                    {
                        "trackId": sponsor_track_id,
                        "integrationExplanation": "Used ChainCo cross-chain hooks for swaps.",
                        "codeReferenceUrls": [
                            "https://github.com/defy27/nexus-protocol/blob/main/contracts/ChainCoHook.sol"
                        ],
                        "feedbackRating": 9,
                        "feedbackComment": "Smooth SDK; faucet docs could be clearer."
                    }
                ]
            }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let step5 = common::parse_json(&b);
    assert_eq!(step5["revision"], 5);
    assert_eq!(step5["completion"]["readyToSubmit"], true);
    assert_eq!(step5["sponsorApplications"].as_array().unwrap().len(), 1);
    let sponsor_app_id = step5["sponsorApplications"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();

    // Updating an existing sponsorApplication preserves its row ID and sets updated_by.
    let (s, _, b) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            "/api/v1/projects/me",
            &p1.session_token,
            &p1.csrf_token,
            json!({
                "expectedRevision": 5,
                "sponsorApplications": [
                    {
                        "trackId": sponsor_track_id,
                        "integrationExplanation": "Updated ChainCo cross-chain hooks explanation.",
                        "codeReferenceUrls": [
                            "https://github.com/defy27/nexus-protocol/blob/main/contracts/ChainCoHook.sol"
                        ],
                        "feedbackRating": 10,
                        "feedbackComment": "Awesome SDK!"
                    }
                ]
            }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let step5b = common::parse_json(&b);
    assert_eq!(step5b["revision"], 6);
    assert_eq!(
        step5b["sponsorApplications"][0]["id"].as_str().unwrap(),
        sponsor_app_id
    );
    let app_row =
        project_sponsor_applications::Entity::find_by_id(Uuid::parse_str(&sponsor_app_id).unwrap())
            .one(&db)
            .await
            .unwrap()
            .unwrap();
    assert_eq!(app_row.updated_by, Some(p1.user.id));

    // 3. Submit fails when team size (1) < minTeamSize (2).
    let (s, _, b) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/projects/me/submit",
            &p1.session_token,
            &p1.csrf_token,
            json!({ "expectedRevision": 6 }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        common::parse_json(&b)["error"]["fields"][0]["path"],
        "teamSize"
    );

    // 4. P2 joins team -> now size 2; stale expectedRevision returns 409, current revision succeeds!
    let (s, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams/join",
            &p2.session_token,
            &p2.csrf_token,
            json!({ "joinCode": join_code }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    let (s, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/projects/me/submit",
            &p2.session_token,
            &p2.csrf_token,
            json!({ "expectedRevision": 5 }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    let (s, _, b) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/projects/me/submit",
            &p2.session_token,
            &p2.csrf_token,
            json!({ "expectedRevision": 6 }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let submitted = common::parse_json(&b);
    assert_eq!(submitted["status"], "SUBMITTED");
    assert_eq!(submitted["revision"], 7);
    assert!(submitted["submittedAt"].is_string());

    // 5. Submitted project allows saving partial working-copy edits before endAt without mutating
    //    `submitted_snapshot`. Incomplete resubmissions are rejected with 422.
    let (s, _, b) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            "/api/v1/projects/me",
            &p1.session_token,
            &p1.csrf_token,
            json!({ "expectedRevision": 7, "tagline": null }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let partial = common::parse_json(&b);
    assert_eq!(partial["revision"], 8);
    assert!(partial["tagline"].is_null());
    assert_eq!(partial["hasUnpublishedChanges"], true);
    assert_eq!(partial["completion"]["readyToSubmit"], false);
    assert_eq!(
        partial["submittedSnapshot"]["tagline"],
        submitted["tagline"]
    );

    let (s, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/projects/me/submit",
            &p1.session_token,
            &p1.csrf_token,
            json!({ "expectedRevision": 8 }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    let (s, _, b) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            "/api/v1/projects/me",
            &p1.session_token,
            &p1.csrf_token,
            json!({
                "expectedRevision": 8,
                "tagline": "Updated before deadline",
                "liveDemoUrl": "https://nexus-v2.defy27.example",
                "pitchDeckUrl": null,
                "deployments": [],
                "sponsorApplications": []
            }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let edited = common::parse_json(&b);
    assert_eq!(edited["revision"], 9);
    assert_eq!(edited["tagline"], "Updated before deadline");
    assert_eq!(edited["liveDemoUrl"], "https://nexus-v2.defy27.example");
    assert!(edited["pitchDeckUrl"].is_null());
    assert!(edited["deployments"].as_array().unwrap().is_empty());
    assert!(edited["sponsorApplications"].as_array().unwrap().is_empty());
    assert_eq!(edited["hasUnpublishedChanges"], true);
    assert_eq!(
        edited["submittedSnapshot"]["tagline"],
        submitted["tagline"]
    );

    let resubmit = |revision| {
        authed_json(
            "POST",
            "/api/v1/projects/me/submit",
            &p2.session_token,
            &p2.csrf_token,
            json!({ "expectedRevision": revision }),
        )
    };
    for revision in [9, 10] {
        let (status, _, body) = common::send(app.clone(), resubmit(revision)).await;
        assert_eq!(status, StatusCode::OK);
        let result = common::parse_json(&body);
        assert_eq!(result["revision"], revision + 1);
        assert_eq!(result["status"], "SUBMITTED");
        assert_eq!(result["tagline"], edited["tagline"]);
        assert_eq!(result["hasUnpublishedChanges"], false);
        assert_eq!(result["submittedSnapshot"]["tagline"], edited["tagline"]);
        assert_eq!(result["submittedAt"], submitted["submittedAt"]);
        let (status, _, _) = common::send(app.clone(), resubmit(revision)).await;
        assert_eq!(status, StatusCode::CONFLICT);
    }

    // 6. Before startAt and after endAt: writes return 403, GET /me still returns 200.
    event_guard.update_window(&db, 2, 24, 2, 4).await;
    let (s, _, _) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            "/api/v1/projects/me",
            &p1.session_token,
            &p1.csrf_token,
            json!({ "expectedRevision": 10, "tagline": "Too early" }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    event_guard.update_window(&db, -48, -1, 2, 4).await;
    let (s, _, _) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            "/api/v1/projects/me",
            &p1.session_token,
            &p1.csrf_token,
            json!({ "expectedRevision": 10, "tagline": "Too late" }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    let (status, _, _) = common::send(app.clone(), resubmit(11)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (s, _, b) = common::send(app, authed_get("/api/v1/projects/me", &p2.session_token)).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(common::parse_json(&b)["revision"], 11);

    let audits = audit_logs::Entity::find()
        .filter(audit_logs::Column::TargetId.eq(project_id))
        .all(&db)
        .await
        .unwrap();
    let actions: Vec<&str> = audits.iter().map(|a| a.action.as_str()).collect();
    assert!(actions.contains(&"PROJECT_CREATED"));
    assert!(actions.contains(&"PROJECT_UPDATED"));
    assert_eq!(
        actions
            .iter()
            .filter(|&&a| a == "PROJECT_SUBMITTED")
            .count(),
        3
    );

    cleanup_all(
        &db,
        &[project_id],
        &[team_id],
        &[main_track_id, sponsor_track_id],
        &[sponsor_id],
    )
    .await;
    p2.cleanup(&db).await;
    p1.cleanup(&db).await;
    event_guard.restore(&db).await;
    admin_fx.cleanup(&db).await;
}

#[tokio::test]
async fn projects_concurrent_create_and_optimistic_revision_conflicts() {
    let (db, config) = common::setup_test_db().await;
    let event_guard = EventWindowGuard::set_window(&db, &config.database_url, -1, 24, 1, 4).await;

    let admin_fx = common::TestAdminSession::create(&db, &config.database_url).await;
    let p1 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p2 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));

    let suffix = &Uuid::new_v4().to_string()[..8];
    let (s, _, b) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": format!("RaceMain {suffix}"), "kind": "MAIN" }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let main_track_id = Uuid::parse_str(common::parse_json(&b)["id"].as_str().unwrap()).unwrap();

    let (s, _, b) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams",
            &p1.session_token,
            &p1.csrf_token,
            json!({ "name": format!("RaceTeam {suffix}") }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let team = common::parse_json(&b);
    let team_id = Uuid::parse_str(team["id"].as_str().unwrap()).unwrap();
    let join_code = team["joinCode"].as_str().unwrap().to_string();

    let (s, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams/join",
            &p2.session_token,
            &p2.csrf_token,
            json!({ "joinCode": join_code }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK);

    // 1. Concurrent create by two teammates -> 1 x 201, 1 x 409.
    let (c1, c2) = tokio::join!(
        common::send(
            app.clone(),
            authed_json(
                "POST",
                "/api/v1/projects",
                &p1.session_token,
                &p1.csrf_token,
                json!({ "name": "First Draft" }),
            ),
        ),
        common::send(
            app.clone(),
            authed_json(
                "POST",
                "/api/v1/projects",
                &p2.session_token,
                &p2.csrf_token,
                json!({ "name": "Second Draft" }),
            ),
        ),
    );
    assert_eq!(
        [c1.0, c2.0]
            .iter()
            .filter(|s| **s == StatusCode::CREATED)
            .count(),
        1
    );
    assert_eq!(
        [c1.0, c2.0]
            .iter()
            .filter(|s| **s == StatusCode::CONFLICT)
            .count(),
        1
    );
    let project_id = [c1, c2]
        .into_iter()
        .find(|(s, _, _)| *s == StatusCode::CREATED)
        .map(|(_, _, b)| Uuid::parse_str(common::parse_json(&b)["id"].as_str().unwrap()).unwrap())
        .unwrap();

    // 2. Concurrent PATCH with same expectedRevision (0) -> 1 x 200, 1 x 409.
    let (u1, u2) = tokio::join!(
        common::send(
            app.clone(),
            authed_json(
                "PATCH",
                "/api/v1/projects/me",
                &p1.session_token,
                &p1.csrf_token,
                json!({
                    "expectedRevision": 0,
                    "name": "Complete Proj",
                    "tagline": "Fast vaults",
                    "description": "Full desc",
                    "howItsMade": "Built fast",
                    "mainTrackId": main_track_id,
                    "sourceCodeUrl": "https://github.com/defy27/race",
                    "liveDemoUrl": "https://race.defy27.example",
                    "logoUrl": "https://cdn.example.com/images/l.webp",
                    "coverImageUrl": "https://cdn.example.com/images/c.webp",
                    "galleryImages": [
                        { "url": "https://cdn.example.com/images/g1.webp" },
                        { "url": "https://cdn.example.com/images/g2.webp" },
                        { "url": "https://cdn.example.com/images/g3.webp" }
                    ],
                    "demoVideoUrl": "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
                    "techStack": { "languages": ["Rust"] },
                    "chains": ["Base"]
                }),
            ),
        ),
        common::send(
            app.clone(),
            authed_json(
                "PATCH",
                "/api/v1/projects/me",
                &p2.session_token,
                &p2.csrf_token,
                json!({
                    "expectedRevision": 0,
                    "name": "Complete Proj",
                    "tagline": "Fast vaults",
                    "description": "Full desc",
                    "howItsMade": "Built fast",
                    "mainTrackId": main_track_id,
                    "sourceCodeUrl": "https://github.com/defy27/race",
                    "liveDemoUrl": "https://race.defy27.example",
                    "logoUrl": "https://cdn.example.com/images/l.webp",
                    "coverImageUrl": "https://cdn.example.com/images/c.webp",
                    "galleryImages": [
                        { "url": "https://cdn.example.com/images/g1.webp" },
                        { "url": "https://cdn.example.com/images/g2.webp" },
                        { "url": "https://cdn.example.com/images/g3.webp" }
                    ],
                    "demoVideoUrl": "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
                    "techStack": { "languages": ["Rust"] },
                    "chains": ["Base"]
                }),
            ),
        ),
    );
    assert_eq!(
        [u1.0, u2.0]
            .iter()
            .filter(|s| **s == StatusCode::OK)
            .count(),
        1
    );
    assert_eq!(
        [u1.0, u2.0]
            .iter()
            .filter(|s| **s == StatusCode::CONFLICT)
            .count(),
        1
    );

    // 3. Concurrent submit with same expectedRevision (1) -> 1 x 200, 1 x 409.
    let (s1, s2) = tokio::join!(
        common::send(
            app.clone(),
            authed_json(
                "POST",
                "/api/v1/projects/me/submit",
                &p1.session_token,
                &p1.csrf_token,
                json!({ "expectedRevision": 1 }),
            ),
        ),
        common::send(
            app,
            authed_json(
                "POST",
                "/api/v1/projects/me/submit",
                &p2.session_token,
                &p2.csrf_token,
                json!({ "expectedRevision": 1 }),
            ),
        ),
    );
    assert_eq!(
        [s1.0, s2.0]
            .iter()
            .filter(|s| **s == StatusCode::OK)
            .count(),
        1
    );
    assert_eq!(
        [s1.0, s2.0]
            .iter()
            .filter(|s| **s == StatusCode::CONFLICT)
            .count(),
        1
    );

    cleanup_all(&db, &[project_id], &[team_id], &[main_track_id], &[]).await;
    p2.cleanup(&db).await;
    p1.cleanup(&db).await;
    event_guard.restore(&db).await;
    admin_fx.cleanup(&db).await;
}

#[tokio::test]
async fn projects_rbac_csrf_validation_url_allowlists_and_redaction() {
    let (db, config) = common::setup_test_db().await;
    let event_guard = EventWindowGuard::set_window(&db, &config.database_url, -1, 24, 1, 4).await;

    let admin_fx = common::TestAdminSession::create(&db, &config.database_url).await;
    let oc_fx = common::TestUserSession::create(&db, PlatformRole::Oc).await;
    let sponsor_fx = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let solo_p = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let team_p = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let prod_app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));
    let dev_app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Development),
    ));

    let suffix = &Uuid::new_v4().to_string()[..8];
    let (s, _, b) = common::send(
        prod_app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/sponsors",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": format!("ValSponsor {suffix}") }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let sponsor_id = Uuid::parse_str(common::parse_json(&b)["id"].as_str().unwrap()).unwrap();

    let (s, _, b) = common::send(
        prod_app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": format!("ValMain {suffix}"), "kind": "MAIN" }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let main_track_id = Uuid::parse_str(common::parse_json(&b)["id"].as_str().unwrap()).unwrap();

    let (s, _, b) = common::send(
        prod_app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": format!("ValSp {suffix}"), "kind": "SPONSOR", "sponsorId": sponsor_id }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let sponsor_track_id = Uuid::parse_str(common::parse_json(&b)["id"].as_str().unwrap()).unwrap();

    // 1. Non-participant roles -> 403; unauth -> 401.
    let unauth = Request::builder()
        .method("GET")
        .uri("/api/v1/projects/me")
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        common::send(prod_app.clone(), unauth).await.0,
        StatusCode::UNAUTHORIZED
    );

    for fx in [
        &admin_fx.session_token,
        &oc_fx.session_token,
        &sponsor_fx.session_token,
    ] {
        assert_eq!(
            common::send(prod_app.clone(), authed_get("/api/v1/projects/me", fx))
                .await
                .0,
            StatusCode::FORBIDDEN
        );
    }

    // 2. Solo participant (no team) -> 403 on create, 404 on get.
    assert_eq!(
        common::send(
            prod_app.clone(),
            authed_json(
                "POST",
                "/api/v1/projects",
                &solo_p.session_token,
                &solo_p.csrf_token,
                json!({}),
            ),
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        common::send(
            prod_app.clone(),
            authed_get("/api/v1/projects/me", &solo_p.session_token),
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );

    // 3. Create team + project for validation checks.
    let (s, _, b) = common::send(
        prod_app.clone(),
        authed_json(
            "POST",
            "/api/v1/teams",
            &team_p.session_token,
            &team_p.csrf_token,
            json!({ "name": format!("ValTeam {suffix}") }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let team_id = Uuid::parse_str(common::parse_json(&b)["id"].as_str().unwrap()).unwrap();

    let (s, _, b) = common::send(
        prod_app.clone(),
        authed_json(
            "POST",
            "/api/v1/projects",
            &team_p.session_token,
            &team_p.csrf_token,
            json!({ "name": "ValProj" }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    let project_id = Uuid::parse_str(common::parse_json(&b)["id"].as_str().unwrap()).unwrap();

    // 4. URL allowlists, track kind mismatches, duplicates, rating bounds, newlines, NUL bytes -> 422.
    for payload in [
        json!({ "expectedRevision": 0 }),
        json!({ "expectedRevision": 0, "tagline": "line1\nline2" }),
        json!({ "expectedRevision": 0, "name": "Bad\0Name" }),
        json!({ "expectedRevision": 0, "demoVideoUrl": "https://vimeo.com/123456" }),
        json!({ "expectedRevision": 0, "demoVideoUrl": "https://youtube.com/watch?v=short" }),
        json!({ "expectedRevision": 0, "demoVideoUrl": "https://youtu.be/dQw4w9WgXcQ//extra/path" }),
        json!({ "expectedRevision": 0, "demoVideoUrl": "https://youtube.com/watch?v=dQw4w9WgXcQ&v=abcdefghijk" }),
        json!({ "expectedRevision": 0, "demoVideoUrl": "https://youtube.com:8443/watch?v=dQw4w9WgXcQ" }),
        json!({ "expectedRevision": 0, "pitchDeckUrl": "https://evil.example.com/deck.pdf" }),
        json!({ "expectedRevision": 0, "pitchDeckUrl": "https://drive.google.com:8443/file/d/abc" }),
        json!({ "expectedRevision": 0, "sourceCodeUrl": "http://github.com/a/b" }),
        json!({ "expectedRevision": 0, "mainTrackId": sponsor_track_id }),
        json!({ "expectedRevision": 0, "sponsorApplications": [{ "trackId": main_track_id }] }),
        json!({
            "expectedRevision": 0,
            "sponsorApplications": [
                { "trackId": sponsor_track_id },
                { "trackId": sponsor_track_id }
            ]
        }),
        json!({
            "expectedRevision": 0,
            "sponsorApplications": [{ "trackId": sponsor_track_id, "feedbackRating": 11 }]
        }),
        json!({
            "expectedRevision": 0,
            "sponsorApplications": [{ "trackId": sponsor_track_id, "feedbackRating": 0 }]
        }),
    ] {
        let (s, _, _) = common::send(
            prod_app.clone(),
            authed_json(
                "PATCH",
                "/api/v1/projects/me",
                &team_p.session_token,
                &team_p.csrf_token,
                payload,
            ),
        )
        .await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    }

    // 5. Unknown field prod-vs-dev error redaction.
    let unknown = json!({ "expectedRevision": 0, "status": "SUBMITTED" });
    let (ps, _, pb) = common::send(
        prod_app.clone(),
        authed_json(
            "PATCH",
            "/api/v1/projects/me",
            &team_p.session_token,
            &team_p.csrf_token,
            unknown.clone(),
        ),
    )
    .await;
    let (ds, _, db_body) = common::send(
        dev_app,
        authed_json(
            "PATCH",
            "/api/v1/projects/me",
            &team_p.session_token,
            &team_p.csrf_token,
            unknown,
        ),
    )
    .await;
    assert_eq!(ps, StatusCode::BAD_REQUEST);
    assert_eq!(ds, StatusCode::BAD_REQUEST);
    let prod_msg = common::parse_json(&pb)["error"]["message"]
        .as_str()
        .unwrap()
        .to_string();
    let dev_msg = common::parse_json(&db_body)["error"]["message"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(!prod_msg.contains("status") && !prod_msg.contains("unknown field"));
    assert!(dev_msg.contains("status") || dev_msg.contains("unknown field"));

    // 6. Oversized PATCH (> 512 KiB) and submit (> 64 KiB) -> 413 PAYLOAD_TOO_LARGE.
    let (s, _, _) = common::send(
        prod_app.clone(),
        authed_json(
            "PATCH",
            "/api/v1/projects/me",
            &team_p.session_token,
            &team_p.csrf_token,
            json!({ "expectedRevision": 0, "description": "x".repeat(520 * 1024) }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::PAYLOAD_TOO_LARGE);

    let (s, _, _) = common::send(
        prod_app.clone(),
        authed_json(
            "POST",
            "/api/v1/projects/me/submit",
            &team_p.session_token,
            &team_p.csrf_token,
            json!({ "expectedRevision": 0, "pad": "x".repeat(70 * 1024) }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::PAYLOAD_TOO_LARGE);

    // 7. Bad CSRF token on writes -> 403.
    for (method, path, body) in [
        ("POST", "/api/v1/projects", json!({})),
        (
            "PATCH",
            "/api/v1/projects/me",
            json!({ "expectedRevision": 0, "tagline": "x" }),
        ),
        (
            "POST",
            "/api/v1/projects/me/submit",
            json!({ "expectedRevision": 0 }),
        ),
    ] {
        let (s, _, _) = common::send(
            prod_app.clone(),
            authed_json(method, path, &team_p.session_token, "bad-csrf", body),
        )
        .await;
        assert_eq!(s, StatusCode::FORBIDDEN);
    }

    // 8. Valid YouTube Shorts and Google Slides URLs accepted.
    let (s, _, b) = common::send(
        prod_app.clone(),
        authed_json(
            "PATCH",
            "/api/v1/projects/me",
            &team_p.session_token,
            &team_p.csrf_token,
            json!({
                "expectedRevision": 0,
                "demoVideoUrl": "https://youtube.com/shorts/dQw4w9WgXcQ",
                "pitchDeckUrl": "https://docs.google.com/presentation/d/abc123/edit"
            }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(
        common::parse_json(&b)["demoVideoUrl"],
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
    );

    // 9. DISQUALIFIED project is immutable (403 on PATCH and submit).
    let row = projects::Entity::find_by_id(project_id)
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    let mut dq: projects::ActiveModel = row.into();
    dq.status = Set(ProjectStatus::Disqualified);
    dq.disqualified_at = Set(Some(Utc::now().fixed_offset()));
    dq.update(&db).await.unwrap();

    let (s, _, _) = common::send(
        prod_app.clone(),
        authed_json(
            "PATCH",
            "/api/v1/projects/me",
            &team_p.session_token,
            &team_p.csrf_token,
            json!({ "expectedRevision": 1, "tagline": "Appeal" }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _, _) = common::send(
        prod_app,
        authed_json(
            "POST",
            "/api/v1/projects/me/submit",
            &team_p.session_token,
            &team_p.csrf_token,
            json!({ "expectedRevision": 1 }),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);

    cleanup_all(
        &db,
        &[project_id],
        &[team_id],
        &[main_track_id, sponsor_track_id],
        &[sponsor_id],
    )
    .await;
    team_p.cleanup(&db).await;
    solo_p.cleanup(&db).await;
    sponsor_fx.cleanup(&db).await;
    oc_fx.cleanup(&db).await;
    admin_fx.cleanup(&db).await;
    event_guard.restore(&db).await;
}
