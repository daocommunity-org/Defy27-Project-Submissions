//! Integration, RBAC, concurrency, and error-redaction tests for Admin/OC Projects (`/api/v1/admin/projects*`).

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::Utc;
use project_submission::config::AppEnv;
use project_submission::models::enums::{PlatformRole, ProjectStatus, TrackKind};
use project_submission::models::{
    audit_logs, project_awards, project_sponsor_applications, projects, team_members, teams,
    track_prizes, tracks,
};
use project_submission::routes::create_router;
use project_submission::state::AppState;
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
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

fn authed_delete(uri: &str, session_token: &str, csrf_token: &str) -> Request<Body> {
    Request::builder()
        .method("DELETE")
        .uri(uri)
        .header(header::COOKIE, format!("hackathon_session={session_token}"))
        .header("origin", "http://localhost:5173")
        .header("x-csrf-token", csrf_token)
        .body(Body::empty())
        .unwrap()
}

async fn insert_track_with_prize(
    db: &DatabaseConnection,
    name: String,
    kind: TrackKind,
    sponsor_id: Option<Uuid>,
    prize_name: &str,
    prize: &str,
    created_by: Uuid,
) -> (tracks::Model, track_prizes::Model) {
    let now = Utc::now().fixed_offset();
    let track = tracks::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(name),
        kind: Set(kind),
        sponsor_id: Set(sponsor_id),
        description: Set(Some("Track desc".to_string())),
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
    .expect("insert track");

    let prize = track_prizes::ActiveModel {
        id: Set(Uuid::new_v4()),
        track_id: Set(track.id),
        prize_name: Set(prize_name.to_string()),
        prize: Set(prize.to_string()),
        description: Set(Some("Winner prize".to_string())),
        display_order: Set(0),
        created_at: Set(now),
        created_by: Set(created_by),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(db)
    .await
    .expect("insert prize");

    (track, prize)
}

async fn insert_team_and_project(
    db: &DatabaseConnection,
    tag: &str,
    owner_id: Uuid,
    status: ProjectStatus,
    main_track_id: Uuid,
    chains: Vec<&str>,
) -> (teams::Model, projects::Model) {
    let now = Utc::now().fixed_offset();
    let code = Uuid::new_v4().simple().to_string()[..10].to_uppercase();
    let team = teams::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(format!("AdminTestTeam-{tag}")),
        join_code: Set(code),
        leader_id: Set(owner_id),
        created_at: Set(now),
        created_by: Set(owner_id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(db)
    .await
    .expect("insert team");

    team_members::ActiveModel {
        team_id: Set(team.id),
        user_id: Set(owner_id),
        joined_at: Set(now),
        created_at: Set(now),
        created_by: Set(owner_id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(db)
    .await
    .expect("insert team_member");

    let submitted_at = if status == ProjectStatus::Draft {
        None
    } else {
        Some(now)
    };
    let project = projects::ActiveModel {
        id: Set(Uuid::new_v4()),
        team_id: Set(team.id),
        slug: Set(format!("admin-proj-{tag}")),
        status: Set(status),
        revision: Set(1),
        name: Set(Some(format!("AdminProj {tag}"))),
        tagline: Set(Some("Tagline".to_string())),
        description: Set(Some("Desc".to_string())),
        how_its_made: Set(Some("Story".to_string())),
        main_track_id: Set(Some(main_track_id)),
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
        chains: Set(json!(chains)),
        deployments: Set(json!([])),
        submitted_at: Set(submitted_at),
        submitted_snapshot: Set(None),
        disqualified_at: Set(None),
        disqualification_reason: Set(None),
        created_at: Set(now),
        created_by: Set(owner_id),
        updated_at: Set(now),
        updated_by: Set(Some(owner_id)),
    }
    .insert(db)
    .await
    .expect("insert project");

    (team, project)
}

#[tokio::test]
async fn admin_and_oc_projects_awards_disqualify_reinstate_and_concurrency() {
    let (db, config) = common::setup_test_db().await;
    let app = create_router(AppState::new(db.clone(), config.clone()));

    let tag = Uuid::new_v4().simple().to_string()[..8].to_string();
    let admin = common::TestAdminSession::create(&db, &config.database_url).await;
    let oc = common::TestUserSession::create(&db, PlatformRole::Oc).await;
    let sponsor = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let p_sub = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p_draft = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let (main_track, main_prize) = insert_track_with_prize(
        &db,
        format!("Main-{tag}"),
        TrackKind::Main,
        None,
        "1st Place",
        "$10,000",
        admin.user.id,
    )
    .await;
    let (sponsor_track, sponsor_prize) = insert_track_with_prize(
        &db,
        format!("Sp-{tag}"),
        TrackKind::Sponsor,
        Some(sponsor.sponsor.as_ref().unwrap().id),
        "Best Use",
        "$2,500 credits",
        admin.user.id,
    )
    .await;

    let (team_sub, proj_sub) = insert_team_and_project(
        &db,
        &format!("sub-{tag}"),
        p_sub.user.id,
        ProjectStatus::Submitted,
        main_track.id,
        vec!["Solana"],
    )
    .await;
    let (team_draft, proj_draft) = insert_team_and_project(
        &db,
        &format!("drf-{tag}"),
        p_draft.user.id,
        ProjectStatus::Draft,
        main_track.id,
        vec!["Base"],
    )
    .await;

    let now = Utc::now().fixed_offset();
    project_sponsor_applications::ActiveModel {
        id: Set(Uuid::new_v4()),
        project_id: Set(proj_sub.id),
        track_id: Set(sponsor_track.id),
        integration_explanation: Set(Some("Integrated SDK".to_string())),
        code_reference_urls: Set(json!(["https://github.com/org/repo/blob/main/lib.rs"])),
        feedback_rating: Set(Some(8)),
        feedback_comment: Set(Some("Great docs!".to_string())),
        created_at: Set(now),
        created_by: Set(p_sub.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    // 1. OC and ADMIN can list both SUBMITTED and DRAFT; PARTICIPANT and SPONSOR get 403.
    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/admin/projects?q={tag}"),
            &oc.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let oc_list = common::parse_json(&body);
    let oc_items = oc_list["items"].as_array().unwrap();
    assert_eq!(oc_items.len(), 2);
    assert_eq!(oc_items[0]["status"], "SUBMITTED");
    assert_eq!(oc_items[1]["status"], "DRAFT");

    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/admin/projects?q={tag}&status=DRAFT"),
            &admin.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        common::parse_json(&body)["items"].as_array().unwrap().len(),
        1
    );

    let (status, _, _) = common::send(
        app.clone(),
        authed_get("/api/v1/admin/projects", &p_sub.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _, _) = common::send(
        app.clone(),
        authed_get("/api/v1/admin/projects", &sponsor.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // 2. Detail view includes email, all sponsor apps, and audit columns.
    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/admin/projects/{}", proj_sub.id),
            &oc.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let detail = common::parse_json(&body);
    assert_eq!(detail["members"][0]["email"], p_sub.user.email);
    assert_eq!(detail["sponsorApplications"].as_array().unwrap().len(), 1);
    assert_eq!(
        detail["sponsorApplications"][0]["feedbackComment"],
        "Great docs!"
    );

    // 3. OC cannot award or disqualify (403).
    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/projects/{}/awards", proj_sub.id),
            &oc.session_token,
            &oc.csrf_token,
            json!({ "prizeId": main_prize.id }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/projects/{}/disqualify", proj_sub.id),
            &oc.session_token,
            &oc.csrf_token,
            json!({ "reason": "nope" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // 4. Cannot award a DRAFT project (409).
    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/projects/{}/awards", proj_draft.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "prizeId": main_prize.id }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // 5. Missing CSRF rejected (403), unknown field rejected (400).
    let (status, _, _) = common::send(
        app.clone(),
        Request::builder()
            .method("POST")
            .uri(format!("/api/v1/admin/projects/{}/awards", proj_sub.id))
            .header(header::CONTENT_TYPE, "application/json")
            .header(
                header::COOKIE,
                format!("hackathon_session={}", admin.session_token),
            )
            .header("origin", "http://localhost:5173")
            .body(Body::from(
                serde_json::to_vec(&json!({ "prizeId": main_prize.id })).unwrap(),
            ))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/projects/{}/awards", proj_sub.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "prizeId": main_prize.id, "extra": true }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // 6. Concurrency race: two simultaneous award assignments -> 1 CREATED + 1 CONFLICT.
    let (r1, r2) = tokio::join!(
        common::send(
            app.clone(),
            authed_json(
                "POST",
                &format!("/api/v1/admin/projects/{}/awards", proj_sub.id),
                &admin.session_token,
                &admin.csrf_token,
                json!({ "prizeId": main_prize.id }),
            ),
        ),
        common::send(
            app.clone(),
            authed_json(
                "POST",
                &format!("/api/v1/admin/projects/{}/awards", proj_sub.id),
                &admin.session_token,
                &admin.csrf_token,
                json!({ "prizeId": main_prize.id }),
            ),
        ),
    );
    let mut statuses = vec![r1.0, r2.0];
    statuses.sort();
    assert_eq!(statuses, vec![StatusCode::CREATED, StatusCode::CONFLICT]);

    // Award a second (sponsor) prize and verify hasAwards filter.
    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/projects/{}/awards", proj_sub.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "prizeId": sponsor_prize.id }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/admin/projects?q={tag}&hasAwards=true"),
            &oc.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let awarded = common::parse_json(&body);
    assert_eq!(awarded["items"].as_array().unwrap().len(), 1);
    assert_eq!(awarded["items"][0]["awards"].as_array().unwrap().len(), 2);

    // Remove one award -> 204; removing again -> 404.
    let (status, _, _) = common::send(
        app.clone(),
        authed_delete(
            &format!(
                "/api/v1/admin/projects/{}/awards/{}",
                proj_sub.id, sponsor_prize.id
            ),
            &admin.session_token,
            &admin.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _, _) = common::send(
        app.clone(),
        authed_delete(
            &format!(
                "/api/v1/admin/projects/{}/awards/{}",
                proj_sub.id, sponsor_prize.id
            ),
            &admin.session_token,
            &admin.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // 7. Empty reason -> 422; concurrent disqualify -> 1 OK + 1 CONFLICT.
    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/projects/{}/disqualify", proj_sub.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "reason": "   " }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (d1, d2) = tokio::join!(
        common::send(
            app.clone(),
            authed_json(
                "POST",
                &format!("/api/v1/admin/projects/{}/disqualify", proj_sub.id),
                &admin.session_token,
                &admin.csrf_token,
                json!({ "reason": "Plagiarism detected" }),
            ),
        ),
        common::send(
            app.clone(),
            authed_json(
                "POST",
                &format!("/api/v1/admin/projects/{}/disqualify", proj_sub.id),
                &admin.session_token,
                &admin.csrf_token,
                json!({ "reason": "Plagiarism detected" }),
            ),
        ),
    );
    let mut dq_statuses = vec![d1.0, d2.0];
    dq_statuses.sort();
    assert_eq!(dq_statuses, vec![StatusCode::OK, StatusCode::CONFLICT]);

    // Reinstate restores SUBMITTED (since submitted_at was set); second reinstate -> 409.
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/projects/{}/reinstate", proj_sub.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "reason": "Appeal approved" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(common::parse_json(&body)["status"], "SUBMITTED");

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/projects/{}/reinstate", proj_sub.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "reason": "Double" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Disqualify + reinstate a DRAFT project restores DRAFT.
    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/projects/{}/disqualify", proj_draft.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "reason": "Policy test" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/projects/{}/reinstate", proj_draft.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "reason": "Restored" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(common::parse_json(&body)["status"], "DRAFT");

    // 8. Additional RBAC/filter checks: OC cannot DELETE award or reinstate; hasAwards=false returns draft.
    let (status, _, _) = common::send(
        app.clone(),
        authed_delete(
            &format!(
                "/api/v1/admin/projects/{}/awards/{}",
                proj_sub.id, main_prize.id
            ),
            &oc.session_token,
            &oc.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/projects/{}/reinstate", proj_sub.id),
            &oc.session_token,
            &oc.csrf_token,
            json!({ "reason": "Unauthorized" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/admin/projects?q={tag}&hasAwards=false"),
            &oc.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let no_awards = common::parse_json(&body);
    assert_eq!(no_awards["items"].as_array().unwrap().len(), 1);
    assert_eq!(no_awards["items"][0]["id"], proj_draft.id.to_string());

    // Verify memberCount & sponsorApplicationCount computed cleanly via GROUP BY.
    let (status, _, body) = common::send(
        app.clone(),
        authed_get(
            &format!("/api/v1/admin/projects?q={tag}&status=SUBMITTED"),
            &oc.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let sub_list = common::parse_json(&body);
    assert_eq!(sub_list["items"][0]["memberCount"], 1);
    assert_eq!(sub_list["items"][0]["sponsorApplicationCount"], 1);

    // 9. Production vs development error message redaction on 404.
    let prod_app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));
    let (status, _, body) = common::send(
        prod_app,
        authed_get(
            &format!("/api/v1/admin/projects/{}", Uuid::new_v4()),
            &admin.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let prod_msg = common::parse_json(&body)["error"]["message"]
        .as_str()
        .unwrap()
        .to_string();

    let dev_app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Development),
    ));
    let (status, _, body) = common::send(
        dev_app,
        authed_get(
            &format!("/api/v1/admin/projects/{}", Uuid::new_v4()),
            &admin.session_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let dev_msg = common::parse_json(&body)["error"]["message"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(dev_msg.contains("project not found"), "dev_msg={dev_msg}");
    assert_ne!(prod_msg, dev_msg);

    // Verify audit entries recorded.
    let audits = audit_logs::Entity::find()
        .filter(audit_logs::Column::ActorId.eq(admin.user.id))
        .filter(audit_logs::Column::TargetType.eq("project"))
        .all(&db)
        .await
        .unwrap();
    let actions: Vec<&str> = audits.iter().map(|a| a.action.as_str()).collect();
    assert!(actions.contains(&"PROJECT_AWARD_ASSIGNED"));
    assert!(actions.contains(&"PROJECT_AWARD_REMOVED"));
    assert!(actions.contains(&"PROJECT_DISQUALIFIED"));
    assert!(actions.contains(&"PROJECT_REINSTATED"));

    // Cleanup.
    project_awards::Entity::delete_many()
        .filter(project_awards::Column::ProjectId.is_in([proj_sub.id, proj_draft.id]))
        .exec(&db)
        .await
        .unwrap();
    project_sponsor_applications::Entity::delete_many()
        .filter(project_sponsor_applications::Column::ProjectId.is_in([proj_sub.id, proj_draft.id]))
        .exec(&db)
        .await
        .unwrap();
    projects::Entity::delete_many()
        .filter(projects::Column::Id.is_in([proj_sub.id, proj_draft.id]))
        .exec(&db)
        .await
        .unwrap();
    for tid in [team_sub.id, team_draft.id] {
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
    p_draft.cleanup(&db).await;
    p_sub.cleanup(&db).await;
    sponsor.cleanup(&db).await;
    oc.cleanup(&db).await;
    admin.cleanup(&db).await;
}

#[tokio::test]
async fn award_enforces_single_winner_and_track_eligibility() {
    let (db, mut config) = common::setup_test_db().await;
    config.app_env = project_submission::config::AppEnv::Development;
    let app = create_router(AppState::new(db.clone(), config.clone()));
    let tag = &Uuid::new_v4().to_string()[..8];

    let admin = common::TestAdminSession::create(&db, &config.database_url).await;
    let sponsor = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let p1 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p2 = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let (main_track_1, main_prize_1) = insert_track_with_prize(
        &db,
        format!("M1-{tag}"),
        TrackKind::Main,
        None,
        "Winner",
        "$5,000",
        admin.user.id,
    )
    .await;
    let (main_track_2, main_prize_2) = insert_track_with_prize(
        &db,
        format!("M2-{tag}"),
        TrackKind::Main,
        None,
        "Winner",
        "$5,000",
        admin.user.id,
    )
    .await;
    let (sponsor_track, sponsor_prize) = insert_track_with_prize(
        &db,
        format!("SP-{tag}"),
        TrackKind::Sponsor,
        Some(sponsor.sponsor.as_ref().unwrap().id),
        "1st Place",
        "$3,000",
        admin.user.id,
    )
    .await;

    let (team1, proj1) = insert_team_and_project(
        &db,
        &format!("p1-{tag}"),
        p1.user.id,
        ProjectStatus::Submitted,
        main_track_1.id,
        vec!["Base"],
    )
    .await;
    let (team2, proj2) = insert_team_and_project(
        &db,
        &format!("p2-{tag}"),
        p2.user.id,
        ProjectStatus::Submitted,
        main_track_1.id,
        vec!["Base"],
    )
    .await;

    // 1. Wrong MAIN track prize -> 409 CONFLICT.
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/projects/{}/awards", proj1.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "prizeId": main_prize_2.id }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "body={body}");
    assert!(
        body.contains("did not apply to this main track"),
        "body={body}"
    );

    // 2. Unapplied SPONSOR track prize -> 409 CONFLICT.
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/projects/{}/awards", proj1.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "prizeId": sponsor_prize.id }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "body={body}");
    assert!(
        body.contains("did not apply to this sponsor track"),
        "body={body}"
    );

    // 3. Eligible MAIN track prize -> 201 CREATED.
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/projects/{}/awards", proj1.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "prizeId": main_prize_1.id }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");

    // 4. Same prize awarded again to the same project -> 409 CONFLICT.
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/projects/{}/awards", proj1.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "prizeId": main_prize_1.id }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "body={body}");
    assert!(
        body.contains("project already has this prize awarded"),
        "body={body}"
    );

    // 5. Same prize awarded to a DIFFERENT project -> 409 CONFLICT (single winner per prize).
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/projects/{}/awards", proj2.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "prizeId": main_prize_1.id }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "body={body}");
    assert!(
        body.contains("already been awarded to another project"),
        "body={body}"
    );

    // Cleanup fixtures in reverse FK order.
    audit_logs::Entity::delete_many()
        .filter(audit_logs::Column::ActorId.eq(admin.user.id))
        .exec(&db)
        .await
        .unwrap();
    project_awards::Entity::delete_many()
        .filter(project_awards::Column::ProjectId.is_in([proj1.id, proj2.id]))
        .exec(&db)
        .await
        .unwrap();
    projects::Entity::delete_many()
        .filter(projects::Column::Id.is_in([proj1.id, proj2.id]))
        .exec(&db)
        .await
        .unwrap();
    for tid in [team1.id, team2.id] {
        team_members::Entity::delete_many()
            .filter(team_members::Column::TeamId.eq(tid))
            .exec(&db)
            .await
            .unwrap();
        teams::Entity::delete_by_id(tid).exec(&db).await.unwrap();
    }
    track_prizes::Entity::delete_many()
        .filter(track_prizes::Column::TrackId.is_in([
            main_track_1.id,
            main_track_2.id,
            sponsor_track.id,
        ]))
        .exec(&db)
        .await
        .unwrap();
    tracks::Entity::delete_many()
        .filter(tracks::Column::Id.is_in([main_track_1.id, main_track_2.id, sponsor_track.id]))
        .exec(&db)
        .await
        .unwrap();
    p2.cleanup(&db).await;
    p1.cleanup(&db).await;
    sponsor.cleanup(&db).await;
    admin.cleanup(&db).await;
}
