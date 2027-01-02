//! Integration and security tests for sponsor stats and formula-safe CSV exports.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::Utc;
use project_submission::models::enums::{PlatformRole, ProjectStatus, TrackKind};
use project_submission::models::{
    project_sponsor_applications, projects, team_members, teams, tracks,
};
use project_submission::routes::create_router;
use project_submission::state::AppState;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use serde_json::json;
use uuid::Uuid;

fn authed_get(uri: &str, session_token: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .header(header::COOKIE, format!("hackathon_session={session_token}"))
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn sponsor_stats_and_all_csv_exports_neutralize_formulas_and_isolate_orgs() {
    let (db, config) = common::setup_test_db().await;
    let app = create_router(AppState::new(db.clone(), config));

    let tag = Uuid::new_v4().simple().to_string()[..8].to_string();
    let oc = common::TestUserSession::create(&db, PlatformRole::Oc).await;
    let sp_a = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let sp_b = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let p1 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p2 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p_draft = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let now = Utc::now().fixed_offset();

    let sp_a_id = sp_a.sponsor.as_ref().unwrap().id;
    let sp_b_id = sp_b.sponsor.as_ref().unwrap().id;

    let track_a = tracks::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(format!("StatsA-{tag}")),
        kind: Set(TrackKind::Sponsor),
        sponsor_id: Set(Some(sp_a_id)),
        description: Set(None),
        qualification_requirements: Set(serde_json::json!([])),
        extra_points: Set(serde_json::json!([])),
        resources: Set(serde_json::json!([])),
        display_order: Set(0),
        created_at: Set(now),
        created_by: Set(oc.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    let track_b = tracks::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(format!("StatsB-{tag}")),
        kind: Set(TrackKind::Sponsor),
        sponsor_id: Set(Some(sp_b_id)),
        description: Set(None),
        qualification_requirements: Set(serde_json::json!([])),
        extra_points: Set(serde_json::json!([])),
        resources: Set(serde_json::json!([])),
        display_order: Set(1),
        created_at: Set(now),
        created_by: Set(oc.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    // Include CSV formula-injection payloads in team/project/comment values.
    let mut team_ids = Vec::new();
    let mut proj_ids = Vec::new();
    let mut mk = |owner: Uuid, team_name: String, slug: String, name: String, st: ProjectStatus| {
        let tid = Uuid::new_v4();
        let pid = Uuid::new_v4();
        team_ids.push(tid);
        proj_ids.push(pid);
        (
            teams::ActiveModel {
                id: Set(tid),
                name: Set(team_name),
                join_code: Set(Uuid::new_v4().simple().to_string()[..10].to_uppercase()),
                leader_id: Set(owner),
                created_at: Set(now),
                created_by: Set(owner),
                updated_at: Set(now),
                updated_by: Set(None),
            },
            team_members::ActiveModel {
                team_id: Set(tid),
                user_id: Set(owner),
                joined_at: Set(now),
                created_at: Set(now),
                created_by: Set(owner),
                updated_at: Set(now),
                updated_by: Set(None),
            },
            projects::ActiveModel {
                id: Set(pid),
                team_id: Set(tid),
                slug: Set(slug),
                status: Set(st),
                revision: Set(1),
                name: Set(Some(name)),
                tagline: Set(Some("Tag, \"quoted\"".to_string())),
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
                submitted_at: Set((st == ProjectStatus::Submitted).then_some(now)),
                submitted_snapshot: Set(None),
                disqualified_at: Set(None),
                disqualification_reason: Set(None),
                created_at: Set(now),
                created_by: Set(owner),
                updated_at: Set(now),
                updated_by: Set(Some(owner)),
            },
        )
    };

    let (t1, tm1, pr1) = mk(
        p1.user.id,
        format!("=SUM(1,1)-{tag}"),
        format!("csv1-{tag}"),
        format!("+CMD|{tag}"),
        ProjectStatus::Submitted,
    );
    let (t2, tm2, pr2) = mk(
        p2.user.id,
        format!("NormalTeam-{tag}"),
        format!("csv2-{tag}"),
        format!("@IMPORT-{tag}"),
        ProjectStatus::Submitted,
    );
    let (t3, tm3, pr3) = mk(
        p_draft.user.id,
        format!("DraftTeam-{tag}"),
        format!("csv3-{tag}"),
        format!("DraftProj-{tag}"),
        ProjectStatus::Draft,
    );
    for t in [t1, t2, t3] {
        t.insert(&db).await.unwrap();
    }
    for tm in [tm1, tm2, tm3] {
        tm.insert(&db).await.unwrap();
    }
    let proj1 = pr1.insert(&db).await.unwrap();
    let proj2 = pr2.insert(&db).await.unwrap();
    let _proj3 = pr3.insert(&db).await.unwrap();

    // Ratings on track_a: 8 and 10 (avg 9.0) + a DRAFT rating of 1 (MUST be excluded!).
    for (pid, tid, uid, rating, comment) in [
        (proj1.id, track_a.id, p1.user.id, 8, "=EVIL_A1"),
        (proj2.id, track_a.id, p2.user.id, 10, "\t=TAB_A2"),
        (_proj3.id, track_a.id, p_draft.user.id, 1, "DRAFT_IGNORED"),
        (proj1.id, track_b.id, p1.user.id, 2, "SECRET_SPONSOR_B"),
    ] {
        project_sponsor_applications::ActiveModel {
            id: Set(Uuid::new_v4()),
            project_id: Set(pid),
            track_id: Set(tid),
            integration_explanation: Set(Some("Pitch".to_string())),
            code_reference_urls: Set(json!(["https://github.com/org/repo/blob/main/a.rs"])),
            feedback_rating: Set(Some(rating)),
            feedback_comment: Set(Some(comment.to_string())),
            created_at: Set(now),
            created_by: Set(uid),
            updated_at: Set(now),
            updated_by: Set(None),
        }
        .insert(&db)
        .await
        .unwrap();
    }

    // 1. GET /api/v1/sponsor/stats for sp_a.
    let (status, _, _) = common::send(
        app.clone(),
        authed_get("/api/v1/sponsor/stats", &p1.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, headers, body) = common::send(
        app.clone(),
        authed_get("/api/v1/sponsor/stats", &sp_a.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(
        headers
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    let stats = common::parse_json(&body);
    assert!(stats["totalSubmittedProjects"].as_u64().unwrap() >= 2);
    assert_eq!(stats["appliedToUsCount"], 2);
    let tr = &stats["tracks"][0];
    assert_eq!(tr["trackId"], track_a.id.to_string());
    assert_eq!(tr["submittedApplicantCount"], 2);
    assert_eq!(tr["ratedCount"], 2);
    assert!((tr["averageFeedbackRating"].as_f64().unwrap() - 9.0).abs() < 1e-6);

    // 2. GET /api/v1/sponsor/projects/export isolates sp_a & neutralizes formulas & blocks track_b.
    let (status, _, _) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/sponsor/projects/export?trackId={}", track_b.id),
            &sp_a.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, headers, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/sponsor/projects/export?q={tag}"),
            &sp_a.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(
        headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("text/csv; charset=utf-8")
    );
    assert!(
        headers
            .get(header::CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok())
            .unwrap()
            .contains("attachment;")
    );
    assert_eq!(
        headers
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    assert_eq!(
        headers
            .get("x-export-truncated")
            .and_then(|v| v.to_str().ok()),
        Some("false")
    );
    assert!(!body.contains("SECRET_SPONSOR_B"));
    assert!(!body.contains("DRAFT_IGNORED"));
    assert!(!body.contains(&p1.user.email));
    // Formula neutralization & track-prefixed multi-track alignment checks.
    assert!(body.contains("'=SUM(1,1)-"));
    assert!(body.contains("'+CMD|"));
    assert!(body.contains("'@IMPORT-"));
    assert!(body.contains(&format!("{}: =EVIL_A1", track_a.name)));
    assert!(body.contains(&format!("\"{}: \t=TAB_A2\"", track_a.name)));
    assert!(body.contains("\"Tag, \"\"quoted\"\"\""));

    // Direct CSV sanitizer edge cases (pipe, LF, VT, FF, zero-width BOM, leading space, NUL).
    use project_submission::utils::csv::sanitize_csv_cell;
    assert_eq!(sanitize_csv_cell("|calc"), "'|calc");
    assert_eq!(sanitize_csv_cell("-1+1"), "'-1+1");
    assert_eq!(sanitize_csv_cell("\t=TAB"), "\"'\t=TAB\"");
    assert_eq!(sanitize_csv_cell("\u{FEFF}=1+1"), "'\u{FEFF}=1+1");
    assert_eq!(sanitize_csv_cell("  =1+1"), "'  =1+1");
    assert_eq!(sanitize_csv_cell("\nhello"), "\"'\nhello\"");
    assert_eq!(sanitize_csv_cell("ab\0cd"), "abcd");

    // 3. Admin/OC CSV exports (teams & projects).
    let (status, _, _) = common::send(
        app.clone(),
        authed_get("/api/v1/admin/exports/teams", &sp_a.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _, _) = common::send(
        app.clone(),
        authed_get("/api/v1/admin/exports/projects", &p1.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/admin/exports/teams?q={tag}"),
            &oc.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert!(body.starts_with("team_id,team_name,join_code,"));
    assert!(body.contains("'=SUM(1,1)-"));
    assert!(body.contains(&p1.user.email));

    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/admin/exports/projects?q={tag}&status=DRAFT"),
            &oc.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert!(body.starts_with("project_id,slug,status,"));
    assert!(body.contains(&format!("DraftProj-{tag}")));
    assert!(!body.contains(&format!("csv1-{tag}")));

    // NUL byte & unknown query field rejected.
    let (status, _, _) = common::send(
        app.clone(),
        authed_get("/api/v1/admin/exports/projects?q=a%00b", &oc.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _, _) = common::send(
        app.clone(),
        authed_get("/api/v1/admin/exports/teams?extra=1", &oc.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Cleanup.
    project_sponsor_applications::Entity::delete_many()
        .filter(project_sponsor_applications::Column::ProjectId.is_in(proj_ids.clone()))
        .exec(&db)
        .await
        .unwrap();
    projects::Entity::delete_many()
        .filter(projects::Column::Id.is_in(proj_ids))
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
    tracks::Entity::delete_many()
        .filter(tracks::Column::Id.is_in([track_a.id, track_b.id]))
        .exec(&db)
        .await
        .unwrap();
    p_draft.cleanup(&db).await;
    p2.cleanup(&db).await;
    p1.cleanup(&db).await;
    sp_b.cleanup(&db).await;
    sp_a.cleanup(&db).await;
    oc.cleanup(&db).await;
}
