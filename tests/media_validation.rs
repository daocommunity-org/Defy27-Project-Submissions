//! Unit and adversarial tests for strict media magic-byte validation and `/api/v1/media/*` guards.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use project_submission::config::AppEnv;
use project_submission::errors::AppError;
use project_submission::models::enums::PlatformRole;
use project_submission::routes::create_router;
use project_submission::state::AppState;
use project_submission::utils::storage::{
    MAX_IMAGE_UPLOAD_BYTES, MAX_VIDEO_UPLOAD_BYTES, MediaKind, sniff_and_validate_media,
};

const VALID_PNG: &[u8] = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR";
const VALID_JPEG: &[u8] = b"\xFF\xD8\xFF\xE0\x00\x10JFIF\x00\x01";
const VALID_WEBP: &[u8] = b"RIFF\x24\x00\x00\x00WEBPVP8 ";
const VALID_MP4: &[u8] = b"\x00\x00\x00\x18ftypisom\x00\x00\x02\x00isomiso2";
const VALID_WEBM: &[u8] = b"\x1A\x45\xDF\xA3\x9F\x42\x86\x81\x01";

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
fn sniff_media_rejects_empty_spoofed_mismatched_and_oversized_files() {
    // Empty file -> 422.
    assert!(matches!(
        sniff_and_validate_media(Vec::new(), MediaKind::Image),
        Err(AppError::ValidationFailed { .. })
    ));

    // XSS/SVG/HTML/GIF disguised as images -> 422.
    for payload in [
        b"<svg onload=alert(1)></svg>".as_slice(),
        b"<!DOCTYPE html><script>alert(1)</script>".as_slice(),
        b"GIF89a\x01\x00\x01\x00".as_slice(),
        b"MZ\x90\x00".as_slice(),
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

    // Unknown MP4 brand -> 422.
    assert!(matches!(
        sniff_and_validate_media(
            b"\x00\x00\x00\x18ftypEVIL\x00\x00\x00\x00".to_vec(),
            MediaKind::Video
        ),
        Err(AppError::ValidationFailed { .. })
    ));

    // Oversized image (5 MiB + 1) and video (50 MiB + 1) -> 413.
    let mut big_img = VALID_PNG.to_vec();
    big_img.resize(MAX_IMAGE_UPLOAD_BYTES + 1, 0);
    assert!(matches!(
        sniff_and_validate_media(big_img, MediaKind::Image),
        Err(AppError::PayloadTooLarge(_))
    ));

    let mut big_vid = VALID_MP4.to_vec();
    big_vid.resize(MAX_VIDEO_UPLOAD_BYTES + 1, 0);
    assert!(matches!(
        sniff_and_validate_media(big_vid, MediaKind::Video),
        Err(AppError::PayloadTooLarge(_))
    ));
}

#[tokio::test]
async fn media_endpoints_enforce_auth_csrf_and_unconfigured_storage_503() {
    let (db, _) = common::setup_test_db().await;
    let mut cfg = common::test_config_with_env(AppEnv::Production);
    // Explicitly disable S3 to verify fail-closed 503 behavior.
    cfg.s3_endpoint.clear();
    cfg.s3_bucket.clear();
    cfg.s3_access_key_id.clear();
    cfg.s3_secret_access_key.clear();
    let app = create_router(AppState::new(db.clone(), cfg));

    let boundary = "----Defy27Boundary";
    let body = multipart_file_body(boundary, "pic.png", "image/png", VALID_PNG);

    // Unauthenticated -> 401.
    let req = Request::builder()
        .method("POST")
        .uri("/api/v1/media/images")
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body.clone()))
        .unwrap();
    let (status, _, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // Authenticated without CSRF -> 403.
    let fx = common::TestUserSession::create(&db, PlatformRole::Participant).await;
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
        .body(Body::from(body.clone()))
        .unwrap();
    let (status, _, _) = common::send(app.clone(), req).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Authenticated + CSRF with unconfigured storage -> 503.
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
        .body(Body::from(body))
        .unwrap();
    let (status, headers, resp_body) = common::send(app, req).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(headers.get(header::CACHE_CONTROL).unwrap(), "no-store");
    assert_eq!(
        common::parse_json(&resp_body)["error"]["code"],
        "SERVICE_UNAVAILABLE"
    );

    fx.cleanup(&db).await;
}
