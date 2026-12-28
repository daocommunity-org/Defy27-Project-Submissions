//! Integration and security tests for the Public Sponsor Directory (`/api/v1/sponsors*`).

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::Utc;
use project_submission::models::enums::{PlatformRole, TrackKind};
use project_submission::models::{track_prizes, tracks};
use project_submission::routes::create_router;
use project_submission::state::AppState;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use uuid::Uuid;

fn public_get(uri: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn public_sponsors_list_search_detail_and_redaction() {
    let (db, config) = common::setup_test_db().await;
    let app = create_router(AppState::new(db.clone(), config));

    let tag = Uuid::new_v4().simple().to_string()[..8].to_string();
    let sponsor_a = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let sponsor_b = common::TestUserSession::create(&db, PlatformRole::Sponsor).await;
    let sp_a_id = sponsor_a.sponsor.as_ref().unwrap().id;
    let sp_b_id = sponsor_b.sponsor.as_ref().unwrap().id;
    let now = Utc::now().fixed_offset();

    let main_track = tracks::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(format!("MainDir-{tag}")),
        kind: Set(TrackKind::Main),
        sponsor_id: Set(None),
        description: Set(Some("Main".to_string())),
        display_order: Set(0),
        created_at: Set(now),
        created_by: Set(sponsor_a.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    let track_a = tracks::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(format!("TrackA-{tag}")),
        kind: Set(TrackKind::Sponsor),
        sponsor_id: Set(Some(sp_a_id)),
        description: Set(Some("Sponsor A track".to_string())),
        display_order: Set(2),
        created_at: Set(now),
        created_by: Set(sponsor_a.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    let track_b = tracks::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(format!("TrackB-{tag}")),
        kind: Set(TrackKind::Sponsor),
        sponsor_id: Set(Some(sp_b_id)),
        description: Set(Some("Sponsor B track".to_string())),
        display_order: Set(1),
        created_at: Set(now),
        created_by: Set(sponsor_b.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    let prize_a = track_prizes::ActiveModel {
        id: Set(Uuid::new_v4()),
        track_id: Set(track_a.id),
        prize_name: Set("Best Integration".to_string()),
        prize: Set("$3,000 credits".to_string()),
        description: Set(None),
        display_order: Set(0),
        created_at: Set(now),
        created_by: Set(sponsor_a.user.id),
        updated_at: Set(now),
        updated_by: Set(None),
    }
    .insert(&db)
    .await
    .unwrap();

    // 1. Public list returns sponsor_a when searching by its unique name, omits audit fields.
    let sp_a_name = sponsor_a.sponsor.as_ref().unwrap().name.replace(' ', "%20");
    let (status, headers, body) = common::send(
        app.clone(),
        public_get(&format!("/api/v1/sponsors?q={sp_a_name}")),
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
    let items = list["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["id"], sp_a_id.to_string());
    assert!(items[0].get("createdBy").is_none());
    assert!(items[0].get("updatedBy").is_none());
    assert!(items[0].get("createdAt").is_none());
    assert!(items[0].get("updatedAt").is_none());

    // LIKE wildcard escaping & NUL byte & unknown field rejection.
    let (status, _, body) = common::send(app.clone(), public_get("/api/v1/sponsors?q=%25")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        common::parse_json(&body)["items"].as_array().unwrap().len(),
        0
    );

    let (status, _, _) =
        common::send(app.clone(), public_get("/api/v1/sponsors?q=bad%00val")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _, _) = common::send(app.clone(), public_get("/api/v1/sponsors?extra=1")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // 2. Public detail includes sponsor_a's track & prize only (excludes MAIN and sponsor_b's track).
    let (status, _, body) = common::send(
        app.clone(),
        public_get(&format!("/api/v1/sponsors/{sp_a_id}")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let detail = common::parse_json(&body);
    assert_eq!(detail["id"], sp_a_id.to_string());
    let sp_tracks = detail["tracks"].as_array().unwrap();
    assert_eq!(sp_tracks.len(), 1);
    assert_eq!(sp_tracks[0]["id"], track_a.id.to_string());
    assert_eq!(sp_tracks[0]["prizes"][0]["id"], prize_a.id.to_string());
    assert_eq!(sp_tracks[0]["prizes"][0]["prize"], "$3,000 credits");
    assert!(detail.get("createdBy").is_none());

    // Missing -> 404, invalid UUID -> 400.
    let (status, _, _) = common::send(
        app.clone(),
        public_get(&format!("/api/v1/sponsors/{}", Uuid::new_v4())),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _, _) = common::send(app.clone(), public_get("/api/v1/sponsors/not-a-uuid")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // Cleanup.
    track_prizes::Entity::delete_by_id(prize_a.id)
        .exec(&db)
        .await
        .unwrap();
    tracks::Entity::delete_many()
        .filter(tracks::Column::Id.is_in([main_track.id, track_a.id, track_b.id]))
        .exec(&db)
        .await
        .unwrap();
    sponsor_b.cleanup(&db).await;
    sponsor_a.cleanup(&db).await;
}
