//! Integration, RBAC, concurrency, and security tests for Admin stats, team overrides, and user kill switch.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::Utc;
use project_submission::models::enums::{PlatformRole, ProjectStatus, TrackKind};
use project_submission::models::{
    audit_logs, project_awards, project_sponsor_applications, projects, team_members, teams,
    track_prizes, tracks,
};
use project_submission::routes::create_router;
use project_submission::state::AppState;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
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

#[tokio::test]
async fn admin_stats_team_overrides_and_user_kill_switch() {
    let (db, config) = common::setup_test_db().await;
    let app = create_router(AppState::new(db.clone(), config.clone()));

    let tag = Uuid::new_v4().simple().to_string()[..8].to_string();
    let admin = common::TestAdminSession::create(&db, &config.database_url).await;
    let oc = common::TestUserSession::create(&db, PlatformRole::Oc).await;
    let p1 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let p2 = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let outsider = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let now = Utc::now().fixed_offset();

    let main_track = tracks::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(format!("OpsMain-{tag}")),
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

    let prize = track_prizes::ActiveModel {
        id: Set(Uuid::new_v4()),
        track_id: Set(main_track.id),
        prize_name: Set("Winner".to_string()),
        prize: Set("$1,000".to_string()),
        description: Set(None),
        display_order: Set(0),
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
        name: Set(format!("OpsTeam-{tag}")),
        join_code: Set(Uuid::new_v4().simple().to_string()[..10].to_uppercase()),
        leader_id: Set(p1.user.id),
        created_at: Set(now),
        created_by: Set(p1.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    for uid in [p1.user.id, p2.user.id] {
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
        slug: Set(format!("ops-proj-{tag}")),
        status: Set(ProjectStatus::Submitted),
        revision: Set(1),
        name: Set(Some(format!("OpsProj {tag}"))),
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
        created_by: Set(p1.user.id),
        updated_at: Set(now),
        updated_by: Set(Some(p1.user.id)),
    }
    .insert(&db)
    .await
    .unwrap();

    project_awards::ActiveModel {
        id: Set(Uuid::new_v4()),
        project_id: Set(proj.id),
        prize_id: Set(prize.id),
        created_at: Set(now),
        created_by: Set(admin.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    // 1. GET /api/v1/admin/stats: OC omits `oc`, ADMIN includes `oc`; PARTICIPANT 403, unauth 401.
    let (status, _, _) = common::send(
        app.clone(),
        Request::builder()
            .method("GET")
            .uri("/api/v1/admin/stats")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _, _) = common::send(
        app.clone(),
        authed_get("/api/v1/admin/stats", &p1.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, body) = common::send(
        app.clone(),
        authed_get("/api/v1/admin/stats", &oc.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let oc_stats = common::parse_json(&body);
    assert!(oc_stats["allowlist"].get("oc").is_none());
    assert!(oc_stats["projects"]["submitted"].as_u64().unwrap() >= 1);
    assert!(oc_stats["projects"]["totalAwards"].as_u64().unwrap() >= 1);
    assert!(
        oc_stats["projects"]["byTrack"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["trackId"] == main_track.id.to_string() && t["submittedCount"] == 1)
    );

    let (status, _, body) = common::send(
        app.clone(),
        authed_get("/api/v1/admin/stats", &admin.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let admin_stats = common::parse_json(&body);
    assert!(admin_stats["allowlist"]["oc"]["active"].as_u64().unwrap() >= 1);
    assert!(
        admin_stats["allowlist"]["totalActive"].as_u64().unwrap()
            > oc_stats["allowlist"]["totalActive"].as_u64().unwrap()
    );

    // 2. Emergency leader transfer: OC 403, outsider 422, same leader 409, valid 200.
    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/teams/{}/transfer-leader", team.id),
            &oc.session_token,
            &oc.csrf_token,
            json!({ "newLeaderId": p2.user.id, "reason": "No perm" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/teams/{}/transfer-leader", team.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "newLeaderId": outsider.user.id, "reason": "Bad target" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/teams/{}/transfer-leader", team.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "newLeaderId": p1.user.id, "reason": "Already leader" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/teams/{}/transfer-leader", team.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "newLeaderId": p2.user.id, "reason": "Leader unreachable" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(
        common::parse_json(&body)["leaderId"],
        p2.user.id.to_string()
    );

    // 3. User kill switch: cannot disable self (409); OC 403; concurrent double-disable -> 1 200 + 1 409.
    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/users/{}/disable", admin.user.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "reason": "Self" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/users/{}/disable", p1.user.id),
            &oc.session_token,
            &oc.csrf_token,
            json!({ "reason": "No perm" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (r1, r2) = tokio::join!(
        common::send(
            app.clone(),
            authed_json(
                "POST",
                &format!("/api/v1/admin/users/{}/disable", p1.user.id),
                &admin.session_token,
                &admin.csrf_token,
                json!({ "reason": "Abuse report" }),
            ),
        ),
        common::send(
            app.clone(),
            authed_json(
                "POST",
                &format!("/api/v1/admin/users/{}/disable", p1.user.id),
                &admin.session_token,
                &admin.csrf_token,
                json!({ "reason": "Abuse report" }),
            ),
        ),
    );
    let mut disable_statuses = vec![r1.0, r2.0];
    disable_statuses.sort();
    assert_eq!(disable_statuses, vec![StatusCode::OK, StatusCode::CONFLICT]);

    // Disabled user's session is dead & public profile hidden.
    let (status, _, _) = common::send(
        app.clone(),
        authed_get("/api/v1/auth/me", &p1.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _, _) = common::send(
        app.clone(),
        Request::builder()
            .method("GET")
            .uri(format!("/api/v1/users/{}", p1.user.id))
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Enable restores account; old session stays dead.
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/users/{}/enable", p1.user.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "reason": "Resolved" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert!(common::parse_json(&body)["disabledAt"].is_null());

    let (status, _, _) = common::send(
        app.clone(),
        authed_get("/api/v1/auth/me", &p1.session_token),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // 4. Emergency force-disband team cascades project/members/awards.
    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "DELETE",
            &format!("/api/v1/admin/teams/{}", team.id),
            &oc.session_token,
            &oc.csrf_token,
            json!({ "reason": "No perm" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "DELETE",
            &format!("/api/v1/admin/teams/{}", team.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "reason": "   " }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "DELETE",
            &format!("/api/v1/admin/teams/{}", team.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "reason": "Duplicate team" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let (status, _, _) = common::send(
        app.clone(),
        authed_json(
            "DELETE",
            &format!("/api/v1/admin/teams/{}", team.id),
            &admin.session_token,
            &admin.csrf_token,
            json!({ "reason": "Double delete" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    assert!(
        projects::Entity::find_by_id(proj.id)
            .one(&db)
            .await
            .unwrap()
            .is_none()
    );

    // Verify audit actions recorded.
    let audits = audit_logs::Entity::find()
        .filter(audit_logs::Column::ActorId.eq(admin.user.id))
        .all(&db)
        .await
        .unwrap();
    let actions: Vec<&str> = audits.iter().map(|a| a.action.as_str()).collect();
    assert!(actions.contains(&"ADMIN_TEAM_LEADER_TRANSFERRED"));
    assert!(actions.contains(&"USER_DISABLED"));
    assert!(actions.contains(&"USER_ENABLED"));
    assert!(actions.contains(&"ADMIN_TEAM_DISBANDED"));

    // Cleanup.
    project_sponsor_applications::Entity::delete_many()
        .filter(project_sponsor_applications::Column::ProjectId.eq(proj.id))
        .exec(&db)
        .await
        .unwrap();
    track_prizes::Entity::delete_by_id(prize.id)
        .exec(&db)
        .await
        .unwrap();
    tracks::Entity::delete_by_id(main_track.id)
        .exec(&db)
        .await
        .unwrap();
    outsider.cleanup(&db).await;
    p2.cleanup(&db).await;
    p1.cleanup(&db).await;
    oc.cleanup(&db).await;
    admin.cleanup(&db).await;
}
