//! Unit and adversarial tests for strict media magic-byte validation and `/api/v1/media/*` guards.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use project_submission::config::AppEnv;
use project_submission::errors::AppError;
use project_submission::models::enums::PlatformRole;
use project_submission::routes::create_router;
use project_submission::services::common::storage::is_media_url_referenced;
use project_submission::state::AppState;
use project_submission::utils::storage::{
    MAX_IMAGE_UPLOAD_BYTES, MAX_VIDEO_UPLOAD_BYTES, MediaKind, StorageClient,
    sniff_and_validate_media,
};

// Minimal valid structural headers (PNG w/ IHDR, JPEG w/ marker & EOI, WebP w/ VP8 , MP4 w/ ftyp box, WebM w/ DocType).
const VALID_PNG: &[u8] = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\x00\x00\x00\x01\x00\x00\x00\x01";
const VALID_JPEG: &[u8] = b"\xFF\xD8\xFF\xE0\x00\x10JFIF\x00\x01\xFF\xD9";
const VALID_WEBP: &[u8] = b"RIFF\x12\x00\x00\x00WEBPVP8 \x06\x00\x00\x00\x00\x00\x00\x00\x00\x00";
const VALID_MP4: &[u8] = b"\x00\x00\x00\x18ftypisom\x00\x00\x02\x00isomiso2";
const VALID_WEBM: &[u8] = b"\x1A\x45\xDF\xA3\x9F\x42\x86\x81\x01\x42\x82\x84webm";
const FAKE_MATROSKA: &[u8] = b"\x1A\x45\xDF\xA3\x9F\x42\x86\x81\x01\x42\x82\x88matroska";

fn multipart_file_body(boundary: &str, filename: &str, content_type: &str, data: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: {content_type}\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(data);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    body
}

#[test]
fn sniff_media_accepts_valid_images_and_videos() {
    let png = sniff_and_validate_media(VALID_PNG.to_vec(), MediaKind::Image).unwrap();
    assert_eq!(png.mime_type, "image/png");
    assert_eq!(png.extension, "png");

    let jpeg = sniff_and_validate_media(VALID_JPEG.to_vec(), MediaKind::Image).unwrap();
    assert_eq!(jpeg.mime_type, "image/jpeg");
    assert_eq!(jpeg.extension, "jpg");

    let webp = sniff_and_validate_media(VALID_WEBP.to_vec(), MediaKind::Image).unwrap();
    assert_eq!(webp.mime_type, "image/webp");
    assert_eq!(webp.extension, "webp");

    let mp4 = sniff_and_validate_media(VALID_MP4.to_vec(), MediaKind::Video).unwrap();
    assert_eq!(mp4.mime_type, "video/mp4");
    assert_eq!(mp4.extension, "mp4");

    let webm = sniff_and_validate_media(VALID_WEBM.to_vec(), MediaKind::Video).unwrap();
    assert_eq!(webm.mime_type, "video/webm");
    assert_eq!(webm.extension, "webm");
}

#[test]
fn sniff_media_rejects_empty_spoofed_truncated_mismatched_and_oversized_files() {
    // Empty file -> 422.
    assert!(matches!(
        sniff_and_validate_media(Vec::new(), MediaKind::Image),
        Err(AppError::ValidationFailed { .. })
    ));

    // XSS/SVG/HTML/GIF/EXE and truncated headers -> 422.
    for payload in [
        b"<svg onload=alert(1)></svg>".as_slice(),
        b"<!DOCTYPE html><script>alert(1)</script>".as_slice(),
        b"GIF89a\x01\x00\x01\x00".as_slice(),
        b"MZ\x90\x00".as_slice(),
        b"\x89PNG\r\n\x1a\n".as_slice(), // truncated PNG (missing IHDR)
        b"\xFF\xD8\xFF".as_slice(),      // truncated JPEG (missing marker byte)
        b"\xFF\xD8\xFF\xE0".as_slice(),  // truncated 4-byte JPEG (too short & missing EOI)
        b"\xFF\xD8\xFF\xE0\x00\x10JFIF\x00\x01\x02\x03".as_slice(), // JPEG missing trailing FF D9 EOI
        b"RIFF\x24\x00\x00\x00WEBP".as_slice(), // truncated WebP (missing VP8 chunk)
    ] {
        assert!(matches!(
            sniff_and_validate_media(payload.to_vec(), MediaKind::Image),
            Err(AppError::ValidationFailed { .. })
        ));
    }

    // Cross-category mismatch (MP4 as image, PNG as video) -> 422.
    assert!(matches!(
        sniff_and_validate_media(VALID_MP4.to_vec(), MediaKind::Image),
        Err(AppError::ValidationFailed { .. })
    ));
    assert!(matches!(
        sniff_and_validate_media(VALID_PNG.to_vec(), MediaKind::Video),
        Err(AppError::ValidationFailed { .. })
    ));

    // Non-WebM Matroska/EBML, unknown MP4 brand, and invalid MP4 box size -> 422.
    for payload in [
        FAKE_MATROSKA,
        b"\x1A\x45\xDF\xA3<script>".as_slice(),
        b"\x00\x00\x00\x18ftypEVIL\x00\x00\x00\x00".as_slice(),
        b"\x00\x00\x00\x18ftypqt  \x00\x00\x00\x00".as_slice(),
        b"\x00\x00\x00\x04ftypisom\x00\x00\x02\x00".as_slice(), // box_size < 16
        b"\xFF\xFF\xFF\xFFftypisom\x00\x00\x02\x00".as_slice(), // box_size > len
    ] {
        assert!(matches!(
            sniff_and_validate_media(payload.to_vec(), MediaKind::Video),
            Err(AppError::ValidationFailed { .. })
        ));
    }

    // Exact allowed boundaries (5 MiB image / 50 MiB video) succeed; +1 byte returns 413.
    let mut exact_img = VALID_PNG.to_vec();
    exact_img.resize(MAX_IMAGE_UPLOAD_BYTES, 0);
    assert!(sniff_and_validate_media(exact_img.clone(), MediaKind::Image).is_ok());
    exact_img.push(0);
    assert!(matches!(
        sniff_and_validate_media(exact_img, MediaKind::Image),
        Err(AppError::PayloadTooLarge(_))
    ));

    let mut exact_vid = VALID_MP4.to_vec();
    exact_vid.resize(MAX_VIDEO_UPLOAD_BYTES, 0);
    assert!(sniff_and_validate_media(exact_vid.clone(), MediaKind::Video).is_ok());
    exact_vid.push(0);
    assert!(matches!(
        sniff_and_validate_media(exact_vid, MediaKind::Video),
        Err(AppError::PayloadTooLarge(_))
    ));
}

#[tokio::test]
async fn media_endpoints_enforce_auth_csrf_json_boundary_errors_and_503() {
    let (db, _) = common::setup_test_db().await;
    let mut cfg = common::test_config_with_env(AppEnv::Production);
    // Explicitly disable S3 to verify fail-closed 503 behavior before buffering.
    cfg.s3_endpoint.clear();
    cfg.s3_bucket.clear();
    cfg.s3_access_key_id.clear();
    cfg.s3_secret_access_key.clear();
    let app = create_router(AppState::new(db.clone(), cfg));

    let boundary = "----Defy27Boundary";
    let body = multipart_file_body(boundary, "pic.png", "image/png", VALID_PNG);
    let fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    for uri in ["/api/v1/media/images", "/api/v1/media/videos"] {
        // Unauthenticated -> 401.
        let req = Request::builder()
            .method("POST")
            .uri(uri)
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body.clone()))
            .unwrap();
        let (status, _, _) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "uri={uri}");

        // Authenticated without CSRF -> 403.
        let req = Request::builder()
            .method("POST")
            .uri(uri)
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            )
            .header(
                header::COOKIE,
                format!("hackathon_session={}", fx.session_token),
            )
            .header("origin", "http://localhost:5173")
            .body(Body::from(body.clone()))
            .unwrap();
        let (status, _, _) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "uri={uri}");

        // Missing/invalid multipart Content-Type returns JSON 400 ErrorEnvelope (not raw text/plain).
        let req = Request::builder()
            .method("POST")
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json")
            .header(
                header::COOKIE,
                format!("hackathon_session={}", fx.session_token),
            )
            .header("origin", "http://localhost:5173")
            .header("x-csrf-token", &fx.csrf_token)
            .body(Body::from("{}"))
            .unwrap();
        let (status, headers, resp_body) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "uri={uri}");
        assert!(
            headers
                .get(header::CONTENT_TYPE)
                .unwrap()
                .to_str()
                .unwrap()
                .contains("application/json")
        );
        let json = common::parse_json(&resp_body);
        assert_eq!(json["error"]["code"], "BAD_REQUEST");
        assert_eq!(
            json["error"]["requestId"],
            headers.get("x-request-id").unwrap().to_str().unwrap()
        );

        // Authenticated + CSRF with unconfigured storage -> 503 immediately.
        let req = Request::builder()
            .method("POST")
            .uri(uri)
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            )
            .header(
                header::COOKIE,
                format!("hackathon_session={}", fx.session_token),
            )
            .header("origin", "http://localhost:5173")
            .header("x-csrf-token", &fx.csrf_token)
            .body(Body::from(body.clone()))
            .unwrap();
        let (status, headers, resp_body) = common::send(app.clone(), req).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "uri={uri}");
        assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
        assert_eq!(
            common::parse_json(&resp_body)["error"]["code"],
            "SERVICE_UNAVAILABLE"
        );
    }

    fx.cleanup(&db).await;
}

#[tokio::test]
async fn media_endpoints_reject_duplicate_extra_and_missing_multipart_fields() {
    let (db, _) = common::setup_test_db().await;
    let mut cfg = common::test_config_with_env(AppEnv::Production);
    // Point at an unreachable local address so handlers pass storage presence check without hitting network.
    cfg.s3_endpoint = "http://127.0.0.1:1".to_string();
    cfg.s3_bucket = "test-bucket".to_string();
    cfg.s3_access_key_id = "test-key".to_string();
    cfg.s3_secret_access_key = "test-secret".to_string();
    cfg.s3_force_path_style = true;
    let app = create_router(AppState::new(db.clone(), cfg));
    let fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;

    let boundary = "----Defy27Edge";
    let extra_field = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"extra\"\r\n\r\nhi\r\n--{boundary}--\r\n"
    );
    let duplicate_file = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a.png\"\r\nContent-Type: image/png\r\n\r\nx\r\n\
         --{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"b.png\"\r\nContent-Type: image/png\r\n\r\ny\r\n--{boundary}--\r\n"
    );
    let empty_multipart = format!("--{boundary}--\r\n");

    for (payload, expected_status) in [
        (extra_field, StatusCode::BAD_REQUEST),
        (duplicate_file, StatusCode::BAD_REQUEST),
        (empty_multipart, StatusCode::UNPROCESSABLE_ENTITY),
    ] {
        let req = Request::builder()
            .method("POST")
            .uri("/api/v1/media/images")
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            )
            .header(
                header::COOKIE,
                format!("hackathon_session={}", fx.session_token),
            )
            .header("origin", "http://localhost:5173")
            .header("x-csrf-token", &fx.csrf_token)
            .body(Body::from(payload))
            .unwrap();
        let (status, _, _) = common::send(app.clone(), req).await;
        assert_eq!(status, expected_status);
    }

    fx.cleanup(&db).await;
}

#[test]
fn storage_client_object_key_from_public_url_enforces_prefix_and_key_safety() {
    let mut cfg = common::test_config_with_env(AppEnv::Production);
    cfg.s3_endpoint = "http://127.0.0.1:9000".to_string();
    cfg.s3_bucket = "defy27-media".to_string();
    cfg.s3_access_key_id = "test-key".to_string();
    cfg.s3_secret_access_key = "test-secret".to_string();
    cfg.s3_public_base_url = "https://cdn.example.com/uploads".to_string();
    let client = StorageClient::from_config(&cfg).expect("storage configured");

    assert_eq!(
        client.object_key_from_public_url("https://cdn.example.com/uploads/images/abc.webp"),
        Some("images/abc.webp")
    );
    assert_eq!(
        client.object_key_from_public_url("https://cdn.example.com/uploads-evil/images/abc.webp"),
        None
    );
    assert_eq!(
        client.object_key_from_public_url("https://other.example.com/uploads/images/abc.webp"),
        None
    );
    assert_eq!(
        client.object_key_from_public_url("https://cdn.example.com/uploads/../secret.webp"),
        None
    );
    assert_eq!(
        client.object_key_from_public_url("https://cdn.example.com/uploads/"),
        None
    );
    assert_eq!(
        client.object_key_from_public_url("https://cdn.example.com/uploads/images/abc.webp?v=1"),
        None
    );
    assert_eq!(
        client.object_key_from_public_url("https://cdn.example.com/uploads/images/abc.webp#frag"),
        None
    );

    // Without S3_PUBLIC_BASE_URL, falls back to endpoint/bucket prefix.
    cfg.s3_public_base_url.clear();
    let fallback_client = StorageClient::from_config(&cfg).expect("storage configured");
    assert_eq!(
        fallback_client
            .object_key_from_public_url("http://127.0.0.1:9000/defy27-media/images/abc.webp"),
        Some("images/abc.webp")
    );
    assert_eq!(
        fallback_client
            .object_key_from_public_url("http://127.0.0.1:9000/other-bucket/images/abc.webp"),
        None
    );
}

#[tokio::test]
async fn is_media_url_referenced_detects_cross_user_avatar_references() {
    use project_submission::models::users;
    use sea_orm::{ActiveModelTrait, EntityTrait, Set};

    let (db, _) = common::setup_test_db().await;
    let fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;
    let url = format!(
        "https://cdn.example.com/uploads/images/{}.webp",
        fx.session.user_id
    );

    assert!(!is_media_url_referenced(&db, &url).await.unwrap());

    let user = users::Entity::find_by_id(fx.session.user_id)
        .one(&db)
        .await
        .unwrap()
        .unwrap();
    let mut active: users::ActiveModel = user.into();
    active.avatar_url = Set(Some(url.clone()));
    active.update(&db).await.unwrap();

    assert!(is_media_url_referenced(&db, &url).await.unwrap());

    fx.cleanup(&db).await;
}

#[test]
fn collect_all_project_media_urls_includes_disqualified_snapshot_urls() {
    use chrono::Utc;
    use project_submission::models::enums::ProjectStatus;
    use project_submission::models::projects;
    use project_submission::services::v1::projects::collect_all_project_media_urls;
    use serde_json::json;
    use uuid::Uuid;

    let now = Utc::now().fixed_offset();
    let project = projects::Model {
        id: Uuid::new_v4(),
        team_id: Uuid::new_v4(),
        slug: "disqualified-proj".to_string(),
        status: ProjectStatus::Disqualified,
        revision: 2,
        name: Some("Disqualified".to_string()),
        tagline: None,
        description: None,
        how_its_made: None,
        main_track_id: None,
        source_code_url: None,
        live_demo_url: None,
        pitch_deck_url: None,
        logo_url: Some("https://cdn.example.com/uploads/images/working-logo.webp".to_string()),
        cover_image_url: None,
        gallery_images: json!([
            { "url": "https://cdn.example.com/uploads/images/working-shot.webp" }
        ]),
        demo_video_url: None,
        tech_stack: json!({}),
        chains: json!([]),
        deployments: json!([]),
        submitted_snapshot: Some(json!({
            "logoUrl": "https://cdn.example.com/uploads/images/snap-logo.webp",
            "coverImageUrl": "https://cdn.example.com/uploads/images/snap-cover.webp",
            "galleryImages": [
                { "url": "https://cdn.example.com/uploads/images/snap-shot.webp" }
            ]
        })),
        submitted_at: Some(now),
        disqualification_reason: Some("rule violation".to_string()),
        disqualified_at: Some(now),
        created_at: now,
        created_by: Uuid::new_v4(),
        updated_at: now,
        updated_by: None,
    };

    let urls = collect_all_project_media_urls(&project);
    for expected in [
        "https://cdn.example.com/uploads/images/working-logo.webp",
        "https://cdn.example.com/uploads/images/working-shot.webp",
        "https://cdn.example.com/uploads/images/snap-logo.webp",
        "https://cdn.example.com/uploads/images/snap-cover.webp",
        "https://cdn.example.com/uploads/images/snap-shot.webp",
    ] {
        assert!(
            urls.iter().any(|u| u == expected),
            "missing expected url: {expected}"
        );
    }
    assert_eq!(urls.len(), 5);
}
