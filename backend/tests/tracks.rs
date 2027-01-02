//! Integration, concurrency, and adversarial tests for Tracks & Prizes (`/api/v1/tracks`, `/api/v1/admin/tracks`).

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use project_submission::config::AppEnv;
use project_submission::models::enums::PlatformRole;
use project_submission::models::{audit_logs, sponsors, track_prizes, tracks};
use project_submission::routes::create_router;
use project_submission::state::AppState;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use serde_json::{Value, json};
use uuid::Uuid;

fn public_get(uri: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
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

async fn cleanup_tracks_and_prizes(
    db: &DatabaseConnection,
    track_ids: &[Uuid],
    prize_ids: &[Uuid],
    sponsor_ids: &[Uuid],
) {
    let mut all_targets = Vec::new();
    all_targets.extend_from_slice(track_ids);
    all_targets.extend_from_slice(prize_ids);
    all_targets.extend_from_slice(sponsor_ids);

    if !track_ids.is_empty() {
        let db_prizes: Vec<Uuid> = track_prizes::Entity::find()
            .filter(track_prizes::Column::TrackId.is_in(track_ids.iter().copied()))
            .all(db)
            .await
            .unwrap()
            .into_iter()
            .map(|p| p.id)
            .collect();
        all_targets.extend(db_prizes);
    }

    if !all_targets.is_empty() {
        audit_logs::Entity::delete_many()
            .filter(audit_logs::Column::TargetId.is_in(all_targets))
            .exec(db)
            .await
            .unwrap();
    }

    if !track_ids.is_empty() {
        track_prizes::Entity::delete_many()
            .filter(track_prizes::Column::TrackId.is_in(track_ids.iter().copied()))
            .exec(db)
            .await
            .unwrap();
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
async fn tracks_and_prizes_full_lifecycle_search_ordering_and_cascade() {
    let (db, config) = common::setup_test_db().await;
    let admin_fx = common::TestAdminSession::create(&db, &config.database_url).await;
    let app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));

    let suffix = &Uuid::new_v4().to_string()[..8];
    let mut track_ids = Vec::new();
    let mut prize_ids = Vec::new();
    let mut sponsor_ids = Vec::new();

    // Create a sponsor org for SPONSOR tracks.
    let sponsor_name = format!("NebulaCloud {suffix}");
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/sponsors",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({
                "name": sponsor_name,
                "websiteUrl": "https://nebulacloud.example.com"
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let sponsor_id = Uuid::parse_str(common::parse_json(&body)["id"].as_str().unwrap()).unwrap();
    sponsor_ids.push(sponsor_id);

    // 1. Create MAIN track (displayOrder = 2) and SPONSOR track (displayOrder = 1).
    let main_name = format!("Open Innovation {suffix}");
    let (status, headers, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({
                "name": format!("  {main_name}  "),
                "kind": "MAIN",
                "description": "  Build anything bold  ",
                "displayOrder": 2
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        headers
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    let main_track = common::parse_json(&body);
    let main_id = Uuid::parse_str(main_track["id"].as_str().unwrap()).unwrap();
    track_ids.push(main_id);
    assert_eq!(main_track["name"], main_name);
    assert_eq!(main_track["kind"], "MAIN");
    assert_eq!(main_track["description"], "Build anything bold");
    assert_eq!(main_track["displayOrder"], 2);
    assert!(main_track.get("sponsor").is_none());

    let sponsor_track_name = format!("Best on Nebula {suffix}");
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({
                "name": sponsor_track_name,
                "kind": "SPONSOR",
                "sponsorId": sponsor_id,
                "displayOrder": 1
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let sponsor_track = common::parse_json(&body);
    let sponsor_track_id = Uuid::parse_str(sponsor_track["id"].as_str().unwrap()).unwrap();
    track_ids.push(sponsor_track_id);
    assert_eq!(sponsor_track["kind"], "SPONSOR");
    assert_eq!(sponsor_track["sponsor"]["id"], sponsor_id.to_string());
    assert_eq!(sponsor_track["sponsor"]["name"], sponsor_name);

    // 2. Add prizes (ordered out of sequence to confirm displayOrder ASC sorting).
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/tracks/{main_id}/prizes"),
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({
                "prizeName": "2nd Place",
                "prize": "$2,500",
                "displayOrder": 2
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let p2_id = Uuid::parse_str(common::parse_json(&body)["id"].as_str().unwrap()).unwrap();
    prize_ids.push(p2_id);

    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/tracks/{main_id}/prizes"),
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({
                "prizeName": "1st Place",
                "prize": "$5,000 + Trophy",
                "description": "Grand winner",
                "displayOrder": 1
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let p1_id = Uuid::parse_str(common::parse_json(&body)["id"].as_str().unwrap()).unwrap();
    prize_ids.push(p1_id);

    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/tracks/{sponsor_track_id}/prizes"),
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({
                "prizeName": "Nebula Top Pick",
                "prize": "$2,000 Cloud Credits",
                "displayOrder": 0
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let sp_prize_id = Uuid::parse_str(common::parse_json(&body)["id"].as_str().unwrap()).unwrap();
    prize_ids.push(sp_prize_id);

    // 3. Public GET /api/v1/tracks: ordering, filtering (kind, sponsorId), and search across name/sponsor/prize.
    let (status, headers, body) = common::send(
        app.clone(),
        public_get(&format!("/api/v1/tracks?q={suffix}")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    let list = common::parse_json(&body);
    let items = list["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["id"], sponsor_track_id.to_string());
    assert_eq!(items[1]["id"], main_id.to_string());
    assert_eq!(items[1]["prizes"][0]["prizeName"], "1st Place");
    assert_eq!(items[1]["prizes"][1]["prizeName"], "2nd Place");

    // Search by sponsor name.
    let (status, _, body) = common::send(
        app.clone(),
        public_get(&format!("/api/v1/tracks?q=nebulacloud%20{suffix}")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let by_sponsor = common::parse_json(&body);
    assert_eq!(by_sponsor["items"].as_array().unwrap().len(), 1);
    assert_eq!(by_sponsor["items"][0]["id"], sponsor_track_id.to_string());

    // Search by prize text scoped to suffix with kind filter.
    let (status, _, body) = common::send(
        app.clone(),
        public_get(&format!(
            "/api/v1/tracks?kind=SPONSOR&sponsorId={sponsor_id}&q=Cloud%20Credits"
        )),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let by_prize = common::parse_json(&body);
    assert_eq!(by_prize["items"][0]["id"], sponsor_track_id.to_string());

    // Single public GET /api/v1/tracks/{track_id}.
    let (status, _, body) = common::send(
        app.clone(),
        public_get(&format!("/api/v1/tracks/{main_id}")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let single = common::parse_json(&body);
    assert_eq!(single["prizes"].as_array().unwrap().len(), 2);

    // 4. PATCH track: clear description with null, switch MAIN -> SPONSOR -> MAIN.
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/admin/tracks/{main_id}"),
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({
                "description": null,
                "kind": "SPONSOR",
                "sponsorId": sponsor_id
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let switched = common::parse_json(&body);
    assert!(switched["description"].is_null());
    assert_eq!(switched["kind"], "SPONSOR");
    assert_eq!(switched["sponsor"]["id"], sponsor_id.to_string());
    assert_eq!(switched["prizes"].as_array().unwrap().len(), 2);

    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/admin/tracks/{main_id}"),
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({
                "kind": "MAIN",
                "sponsorId": null
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let reverted = common::parse_json(&body);
    assert_eq!(reverted["kind"], "MAIN");
    assert!(reverted.get("sponsor").is_none());

    // 5. PATCH prize & DELETE single prize.
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/admin/tracks/{main_id}/prizes/{p1_id}"),
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({
                "prize": "$6,000 + Hardware Kit",
                "description": null
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let patched_prize = common::parse_json(&body);
    assert_eq!(patched_prize["prize"], "$6,000 + Hardware Kit");
    assert!(patched_prize["description"].is_null());

    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "DELETE",
            &format!("/api/v1/admin/tracks/{main_id}/prizes/{p2_id}"),
            &admin_fx.session_token,
            &admin_fx.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // 6. DELETE track cascades remaining prize (p1_id) and records audit log.
    let (status, _, _) = common::send(
        app.clone(),
        authed_empty(
            "DELETE",
            &format!("/api/v1/admin/tracks/{main_id}"),
            &admin_fx.session_token,
            &admin_fx.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert!(
        track_prizes::Entity::find_by_id(p1_id)
            .one(&db)
            .await
            .unwrap()
            .is_none()
    );

    let delete_audit = audit_logs::Entity::find()
        .filter(audit_logs::Column::TargetId.eq(main_id))
        .filter(audit_logs::Column::Action.eq("TRACK_DELETED"))
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(delete_audit.metadata["deletedPrizeCount"], 1);

    cleanup_tracks_and_prizes(&db, &track_ids, &prize_ids, &sponsor_ids).await;
    admin_fx.cleanup(&db).await;
}

#[tokio::test]
async fn tracks_and_prizes_concurrent_conflicts_and_delete_races() {
    let (db, config) = common::setup_test_db().await;
    let admin_fx = common::TestAdminSession::create(&db, &config.database_url).await;
    let app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));

    let suffix = &Uuid::new_v4().to_string()[..8];
    let mut track_ids = Vec::new();
    let mut prize_ids = Vec::new();

    // 1. Concurrent duplicate track create (case + whitespace variants).
    let (c1, c2) = tokio::join!(
        common::send(
            app.clone(),
            authed_json(
                "POST",
                "/api/v1/admin/tracks",
                &admin_fx.session_token,
                &admin_fx.csrf_token,
                json!({ "name": format!("RaceTrack-{suffix}"), "kind": "MAIN" }),
            ),
        ),
        common::send(
            app.clone(),
            authed_json(
                "POST",
                "/api/v1/admin/tracks",
                &admin_fx.session_token,
                &admin_fx.csrf_token,
                json!({ "name": format!("  racetrack-{suffix}  "), "kind": "MAIN" }),
            ),
        ),
    );
    let statuses = [c1.0, c2.0];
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
    let track1_id = [c1, c2]
        .into_iter()
        .find(|(s, _, _)| *s == StatusCode::CREATED)
        .map(|(_, _, b)| Uuid::parse_str(common::parse_json(&b)["id"].as_str().unwrap()).unwrap())
        .unwrap();
    track_ids.push(track1_id);

    // Create a second track for rename conflict.
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": format!("SecondTrack-{suffix}"), "kind": "MAIN" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let track2_id = Uuid::parse_str(common::parse_json(&body)["id"].as_str().unwrap()).unwrap();
    track_ids.push(track2_id);

    // 2. Concurrent duplicate prize create in the same track.
    let (p1, p2) = tokio::join!(
        common::send(
            app.clone(),
            authed_json(
                "POST",
                &format!("/api/v1/admin/tracks/{track1_id}/prizes"),
                &admin_fx.session_token,
                &admin_fx.csrf_token,
                json!({ "prizeName": "Winner", "prize": "$1,000" }),
            ),
        ),
        common::send(
            app.clone(),
            authed_json(
                "POST",
                &format!("/api/v1/admin/tracks/{track1_id}/prizes"),
                &admin_fx.session_token,
                &admin_fx.csrf_token,
                json!({ "prizeName": "  winner  ", "prize": "$1,500" }),
            ),
        ),
    );
    let p_statuses = [p1.0, p2.0];
    assert_eq!(
        p_statuses
            .iter()
            .filter(|s| **s == StatusCode::CREATED)
            .count(),
        1
    );
    assert_eq!(
        p_statuses
            .iter()
            .filter(|s| **s == StatusCode::CONFLICT)
            .count(),
        1
    );
    for (s, _, b) in [p1, p2] {
        if s == StatusCode::CREATED {
            prize_ids
                .push(Uuid::parse_str(common::parse_json(&b)["id"].as_str().unwrap()).unwrap());
        }
    }

    // 3. Concurrent rename conflict to the same case-insensitive name.
    let (u1, u2) = tokio::join!(
        common::send(
            app.clone(),
            authed_json(
                "PATCH",
                &format!("/api/v1/admin/tracks/{track1_id}"),
                &admin_fx.session_token,
                &admin_fx.csrf_token,
                json!({ "name": format!("SharedTrack-{suffix}") }),
            ),
        ),
        common::send(
            app.clone(),
            authed_json(
                "PATCH",
                &format!("/api/v1/admin/tracks/{track2_id}"),
                &admin_fx.session_token,
                &admin_fx.csrf_token,
                json!({ "name": format!("sharedtrack-{suffix}") }),
            ),
        ),
    );
    let u_statuses = [u1.0, u2.0];
    assert_eq!(
        u_statuses.iter().filter(|s| **s == StatusCode::OK).count(),
        1
    );
    assert_eq!(
        u_statuses
            .iter()
            .filter(|s| **s == StatusCode::CONFLICT)
            .count(),
        1
    );

    // 4. Concurrent prize create vs parent track DELETE -> no 500, zero orphan rows.
    let (pr_res, del_res) = tokio::join!(
        common::send(
            app.clone(),
            authed_json(
                "POST",
                &format!("/api/v1/admin/tracks/{track1_id}/prizes"),
                &admin_fx.session_token,
                &admin_fx.csrf_token,
                json!({ "prizeName": "Last Second", "prize": "$500" }),
            ),
        ),
        common::send(
            app.clone(),
            authed_empty(
                "DELETE",
                &format!("/api/v1/admin/tracks/{track1_id}"),
                &admin_fx.session_token,
                &admin_fx.csrf_token,
            ),
        ),
    );
    assert_eq!(del_res.0, StatusCode::NO_CONTENT);
    assert!(
        matches!(pr_res.0, StatusCode::CREATED | StatusCode::NOT_FOUND),
        "unexpected concurrent prize create status: {}",
        pr_res.0
    );
    if pr_res.0 == StatusCode::CREATED {
        prize_ids
            .push(Uuid::parse_str(common::parse_json(&pr_res.2)["id"].as_str().unwrap()).unwrap());
    }
    assert!(
        tracks::Entity::find_by_id(track1_id)
            .one(&db)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        track_prizes::Entity::find()
            .filter(track_prizes::Column::TrackId.eq(track1_id))
            .all(&db)
            .await
            .unwrap()
            .is_empty()
    );

    cleanup_tracks_and_prizes(&db, &track_ids, &prize_ids, &[]).await;
    admin_fx.cleanup(&db).await;
}

#[tokio::test]
async fn tracks_and_prizes_rbac_csrf_idor_validation_and_redaction() {
    let (db, config) = common::setup_test_db().await;
    let admin_fx = common::TestAdminSession::create(&db, &config.database_url).await;
    let oc_fx = common::TestUserSession::create(&db, PlatformRole::Oc).await;
    let sponsor_fx = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let participant_fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let prod_app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Production),
    ));
    let dev_app = create_router(AppState::new(
        db.clone(),
        common::test_config_with_env(AppEnv::Development),
    ));

    let suffix = &Uuid::new_v4().to_string()[..8];
    let (status, _, body) = common::send(
        prod_app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": format!("TrackA-{suffix}"), "kind": "MAIN" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let track_a = Uuid::parse_str(common::parse_json(&body)["id"].as_str().unwrap()).unwrap();

    let (status, _, body) = common::send(
        prod_app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": format!("TrackB-{suffix}"), "kind": "MAIN" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let track_b = Uuid::parse_str(common::parse_json(&body)["id"].as_str().unwrap()).unwrap();

    let (status, _, body) = common::send(
        prod_app.clone(),
        authed_json(
            "POST",
            &format!("/api/v1/admin/tracks/{track_b}/prizes"),
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "prizeName": "TrackB Exclusive", "prize": "$999" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let prize_b = Uuid::parse_str(common::parse_json(&body)["id"].as_str().unwrap()).unwrap();

    // 1. Unauthenticated -> 401; OC, SPONSOR, PARTICIPANT -> 403 on all 6 write routes.
    for req in [
        Request::builder()
            .method("POST")
            .uri("/api/v1/admin/tracks")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"name":"X","kind":"MAIN"}"#))
            .unwrap(),
        Request::builder()
            .method("PATCH")
            .uri(format!("/api/v1/admin/tracks/{track_a}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"name":"X"}"#))
            .unwrap(),
        Request::builder()
            .method("DELETE")
            .uri(format!("/api/v1/admin/tracks/{track_a}"))
            .body(Body::empty())
            .unwrap(),
        Request::builder()
            .method("POST")
            .uri(format!("/api/v1/admin/tracks/{track_a}/prizes"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"prizeName":"P","prize":"$1"}"#))
            .unwrap(),
        Request::builder()
            .method("PATCH")
            .uri(format!("/api/v1/admin/tracks/{track_b}/prizes/{prize_b}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"prize":"$2"}"#))
            .unwrap(),
        Request::builder()
            .method("DELETE")
            .uri(format!("/api/v1/admin/tracks/{track_b}/prizes/{prize_b}"))
            .body(Body::empty())
            .unwrap(),
    ] {
        let (status, _, _) = common::send(prod_app.clone(), req).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    for fx in [&oc_fx, &sponsor_fx, &participant_fx] {
        for req in [
            authed_json(
                "POST",
                "/api/v1/admin/tracks",
                &fx.session_token,
                &fx.csrf_token,
                json!({ "name": "Nope", "kind": "MAIN" }),
            ),
            authed_json(
                "PATCH",
                &format!("/api/v1/admin/tracks/{track_a}"),
                &fx.session_token,
                &fx.csrf_token,
                json!({ "name": "Nope" }),
            ),
            authed_empty(
                "DELETE",
                &format!("/api/v1/admin/tracks/{track_a}"),
                &fx.session_token,
                &fx.csrf_token,
            ),
            authed_json(
                "POST",
                &format!("/api/v1/admin/tracks/{track_a}/prizes"),
                &fx.session_token,
                &fx.csrf_token,
                json!({ "prizeName": "Nope", "prize": "$1" }),
            ),
            authed_json(
                "PATCH",
                &format!("/api/v1/admin/tracks/{track_b}/prizes/{prize_b}"),
                &fx.session_token,
                &fx.csrf_token,
                json!({ "prize": "$2" }),
            ),
            authed_empty(
                "DELETE",
                &format!("/api/v1/admin/tracks/{track_b}/prizes/{prize_b}"),
                &fx.session_token,
                &fx.csrf_token,
            ),
        ] {
            let (status, _, _) = common::send(prod_app.clone(), req).await;
            assert_eq!(status, StatusCode::FORBIDDEN);
        }
    }

    // 2. Bad CSRF -> 403.
    let (status, _, _) = common::send(
        prod_app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            "bad-csrf",
            json!({ "name": "BadCsrf", "kind": "MAIN" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // 3. Cross-track IDOR on prize PATCH/DELETE -> 404, prize_b untouched.
    let (status, _, _) = common::send(
        prod_app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/admin/tracks/{track_a}/prizes/{prize_b}"),
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "prize": "$0" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = common::send(
        prod_app.clone(),
        authed_empty(
            "DELETE",
            &format!("/api/v1/admin/tracks/{track_a}/prizes/{prize_b}"),
            &admin_fx.session_token,
            &admin_fx.csrf_token,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let still_there = track_prizes::Entity::find_by_id(prize_b)
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(still_there.prize, "$999");

    // 4. Invariant, validation, and missing-sponsor checks.
    let (status, _, _) = common::send(
        prod_app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": "BadMain", "kind": "MAIN", "sponsorId": Uuid::new_v4() }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _, _) = common::send(
        prod_app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": "BadSponsor", "kind": "SPONSOR" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _, _) = common::send(
        prod_app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": "MissingSponsor", "kind": "SPONSOR", "sponsorId": Uuid::new_v4() }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    for bad_track in [
        json!({ "name": "   ", "kind": "MAIN" }),
        json!({ "name": "Bad\0Name", "kind": "MAIN" }),
        json!({ "name": "a".repeat(121), "kind": "MAIN" }),
        json!({ "name": "BadDesc", "kind": "MAIN", "description": "x\0y" }),
        json!({ "name": "BadOrderLow", "kind": "MAIN", "displayOrder": -1 }),
        json!({ "name": "BadOrderHigh", "kind": "MAIN", "displayOrder": 10001 }),
    ] {
        let (status, _, _) = common::send(
            prod_app.clone(),
            authed_json(
                "POST",
                "/api/v1/admin/tracks",
                &admin_fx.session_token,
                &admin_fx.csrf_token,
                bad_track,
            ),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    // Empty PATCH {} -> 422.
    let (status, _, _) = common::send(
        prod_app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/admin/tracks/{track_a}"),
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Public query edge cases: q=%00 -> 422, q=%25 escapes LIKE wildcard, page=u64::MAX -> 422.
    let (status, _, _) = common::send(prod_app.clone(), public_get("/api/v1/tracks?q=%00")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _, body) =
        common::send(prod_app.clone(), public_get("/api/v1/tracks?q=%25")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        !common::parse_json(&body)["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["id"] == track_a.to_string())
    );
    let (status, _, _) = common::send(
        prod_app.clone(),
        public_get(&format!("/api/v1/tracks?page={}", u64::MAX)),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    // Unknown field prod-vs-dev error redaction.
    let bad_unknown = json!({ "name": "Ok", "kind": "MAIN", "sneaky": true });
    let (prod_status, _, prod_body) = common::send(
        prod_app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            bad_unknown.clone(),
        ),
    )
    .await;
    let (dev_status, _, dev_body) = common::send(
        dev_app,
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            bad_unknown,
        ),
    )
    .await;
    assert_eq!(prod_status, StatusCode::BAD_REQUEST);
    assert_eq!(dev_status, StatusCode::BAD_REQUEST);
    let prod_msg = common::parse_json(&prod_body)["error"]["message"]
        .as_str()
        .unwrap()
        .to_string();
    let dev_msg = common::parse_json(&dev_body)["error"]["message"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(!prod_msg.contains("sneaky") && !prod_msg.contains("unknown field"));
    assert!(dev_msg.contains("sneaky") || dev_msg.contains("unknown field"));

    // Body limits: > 256 KiB on track JSON write and > 4 KiB on DELETE -> 413.
    let (status, _, _) = common::send(
        prod_app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin_fx.session_token,
            &admin_fx.csrf_token,
            json!({ "name": "x".repeat(260 * 1024), "kind": "MAIN" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);

    let big_del = Request::builder()
        .method("DELETE")
        .uri(format!("/api/v1/admin/tracks/{track_a}"))
        .header(
            header::COOKIE,
            format!("hackathon_session={}", admin_fx.session_token),
        )
        .header("origin", "http://localhost:5173")
        .header("x-csrf-token", &admin_fx.csrf_token)
        .header(header::CONTENT_LENGTH, 5 * 1024)
        .body(Body::from(vec![b'a'; 5 * 1024]))
        .unwrap();
    let (status, _, _) = common::send(prod_app, big_del).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);

    cleanup_tracks_and_prizes(&db, &[track_a, track_b], &[prize_b], &[]).await;
    participant_fx.cleanup(&db).await;
    sponsor_fx.cleanup(&db).await;
    oc_fx.cleanup(&db).await;
    admin_fx.cleanup(&db).await;
}

#[tokio::test]
async fn track_challenge_details_crud_public_and_validation() {
    let (db, config) = common::setup_test_db().await;
    let admin = common::TestAdminSession::create(&db, &config.database_url).await;
    let app = create_router(AppState::new(db.clone(), config));
    let tag = Uuid::new_v4().simple().to_string()[..8].to_string();

    // Create a sponsor org to verify GET /api/v1/sponsors/{id} exposes challenge fields too.
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/sponsors",
            &admin.session_token,
            &admin.csrf_token,
            json!({ "name": format!("HederaTest-{tag}") }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    let sponsor_id = Uuid::parse_str(common::parse_json(&body)["id"].as_str().unwrap()).unwrap();

    // 1. Validation rejects > 10000 description, blank items, > 20 items, and http:// resource URL.
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin.session_token,
            &admin.csrf_token,
            json!({
                "name": format!("BadTrack-{tag}"),
                "kind": "SPONSOR",
                "sponsorId": sponsor_id,
                "description": "a".repeat(10_001),
                "qualificationRequirements": ["  "],
                "extraPoints": vec!["ok"; 21],
                "resources": [{ "label": "Insecure", "url": "http://docs.hedera.com" }],
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "body={body}");
    assert_eq!(
        common::parse_json(&body)["error"]["code"],
        "VALIDATION_FAILED"
    );

    // 2. Create with > 2000 char Markdown description + structured challenge details.
    let long_desc = format!(
        "An agent that earns more than it costs is a business.\n\n{}",
        "Build autonomous economic workflows on Hedera. ".repeat(55)
    );
    assert!(long_desc.len() > 2000 && long_desc.len() <= 10_000);

    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "POST",
            "/api/v1/admin/tracks",
            &admin.session_token,
            &admin.csrf_token,
            json!({
                "name": format!("HederaAgents-{tag}"),
                "kind": "SPONSOR",
                "sponsorId": sponsor_id,
                "description": long_desc,
                "qualificationRequirements": [
                    "  An agent with its own Hedera account that both earns and spends.  ",
                    "Public GitHub repo with a README."
                ],
                "extraPoints": ["Running on mainnet with real revenue."],
                "resources": [
                    { "label": "  Hedera Discord  ", "url": "https://hedera.com/discord" },
                    { "label": "Hedera developer docs", "url": "https://docs.hedera.com/" }
                ]
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    let created = common::parse_json(&body);
    let track_id = Uuid::parse_str(created["id"].as_str().unwrap()).unwrap();
    assert_eq!(created["description"], long_desc.trim());
    assert_eq!(
        created["qualificationRequirements"][0],
        "An agent with its own Hedera account that both earns and spends."
    );
    assert_eq!(created["extraPoints"].as_array().unwrap().len(), 1);
    assert_eq!(created["resources"][0]["label"], "Hedera Discord");
    assert_eq!(created["resources"][0]["url"], "https://hedera.com/discord");

    // 3. Public track detail and public sponsor detail both expose the new fields.
    let (status, _, body) = common::send(
        app.clone(),
        public_get(&format!("/api/v1/tracks/{track_id}")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let pub_track = common::parse_json(&body);
    assert_eq!(
        pub_track["qualificationRequirements"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(pub_track["resources"].as_array().unwrap().len(), 2);

    let (status, _, body) = common::send(
        app.clone(),
        public_get(&format!("/api/v1/sponsors/{sponsor_id}")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let pub_sponsor = common::parse_json(&body);
    assert_eq!(
        pub_sponsor["tracks"][0]["extraPoints"][0],
        "Running on mainnet with real revenue."
    );
    assert_eq!(
        pub_sponsor["tracks"][0]["resources"][1]["url"],
        "https://docs.hedera.com/"
    );

    // 4. PATCH updates extraPoints and clears resources with [].
    let (status, _, body) = common::send(
        app.clone(),
        authed_json(
            "PATCH",
            &format!("/api/v1/admin/tracks/{track_id}"),
            &admin.session_token,
            &admin.csrf_token,
            json!({
                "extraPoints": ["Mainnet revenue", "HCS ledger"],
                "resources": [],
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let patched = common::parse_json(&body);
    assert_eq!(patched["extraPoints"].as_array().unwrap().len(), 2);
    assert_eq!(patched["resources"].as_array().unwrap().len(), 0);
    // Omitted field stays intact.
    assert_eq!(
        patched["qualificationRequirements"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    cleanup_tracks_and_prizes(&db, &[track_id], &[], &[sponsor_id]).await;
    admin.cleanup(&db).await;
}
