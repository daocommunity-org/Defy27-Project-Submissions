//! Integration tests for `AppError` JSON envelopes and `ValidatedJson<T>`.

mod common;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::post;
use project_submission::errors::{AppError, FieldError};
use project_submission::middleware::validate::ValidatedJson;
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SamplePayload {
    #[validate(length(min = 2, max = 20, message = "Must be 2-20 chars"))]
    display_name: String,
    #[validate(email(message = "Must be a valid email"))]
    email: String,
}

async fn echo_validated(ValidatedJson(payload): ValidatedJson<SamplePayload>) -> impl IntoResponse {
    (StatusCode::OK, axum::Json(payload))
}

fn validation_router() -> Router {
    Router::new().route("/validate", post(echo_validated))
}

async fn error_response(err: AppError) -> (StatusCode, serde_json::Value) {
    let resp = err.into_response();
    let status = resp.status();
    let bytes = http_body_util::BodyExt::collect(resp.into_body())
        .await
        .unwrap()
        .to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap();
    (status, json)
}

#[tokio::test]
async fn app_error_maps_all_variants_to_uniform_envelope() {
    let cases = vec![
        (
            AppError::BadRequest("bad input".into()),
            StatusCode::BAD_REQUEST,
            "BAD_REQUEST",
            "bad input",
        ),
        (
            AppError::Unauthenticated,
            StatusCode::UNAUTHORIZED,
            "UNAUTHENTICATED",
            "Authentication required",
        ),
        (
            AppError::Forbidden("no access".into()),
            StatusCode::FORBIDDEN,
            "FORBIDDEN",
            "no access",
        ),
        (
            AppError::CsrfInvalid("bad csrf".into()),
            StatusCode::FORBIDDEN,
            "CSRF_INVALID",
            "bad csrf",
        ),
        (
            AppError::DeadlinePassed("closed".into()),
            StatusCode::FORBIDDEN,
            "DEADLINE_PASSED",
            "closed",
        ),
        (
            AppError::NotFound("missing".into()),
            StatusCode::NOT_FOUND,
            "NOT_FOUND",
            "missing",
        ),
        (
            AppError::Conflict("duplicate".into()),
            StatusCode::CONFLICT,
            "CONFLICT",
            "duplicate",
        ),
        (
            AppError::RevisionConflict("stale".into()),
            StatusCode::CONFLICT,
            "REVISION_CONFLICT",
            "stale",
        ),
        (
            AppError::PayloadTooLarge("too big".into()),
            StatusCode::PAYLOAD_TOO_LARGE,
            "PAYLOAD_TOO_LARGE",
            "too big",
        ),
        (
            AppError::PreconditionRequired("need if-match".into()),
            StatusCode::PRECONDITION_REQUIRED,
            "PRECONDITION_REQUIRED",
            "need if-match",
        ),
        (
            AppError::RateLimited("slow down".into()),
            StatusCode::TOO_MANY_REQUESTS,
            "RATE_LIMITED",
            "slow down",
        ),
        (
            AppError::ServiceUnavailable("down".into()),
            StatusCode::SERVICE_UNAVAILABLE,
            "SERVICE_UNAVAILABLE",
            "down",
        ),
    ];

    for (err, expected_status, expected_code, expected_msg) in cases {
        let (status, json) = error_response(err).await;
        assert_eq!(status, expected_status);
        assert_eq!(json["error"]["code"], expected_code);
        assert_eq!(json["error"]["message"], expected_msg);
        assert!(json["error"].get("fields").is_none());
    }
}

#[tokio::test]
async fn app_error_includes_fields_on_validation_failed() {
    let err = AppError::ValidationFailed {
        message: "Request validation failed".into(),
        fields: vec![FieldError {
            path: "displayName".into(),
            code: "length".into(),
            message: "Must be 2-20 chars".into(),
        }],
    };
    let (status, json) = error_response(err).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(json["error"]["code"], "VALIDATION_FAILED");
    assert_eq!(json["error"]["fields"].as_array().unwrap().len(), 1);
    assert_eq!(json["error"]["fields"][0]["path"], "displayName");
    assert_eq!(json["error"]["fields"][0]["code"], "length");
    assert_eq!(json["error"]["fields"][0]["message"], "Must be 2-20 chars");
}

#[tokio::test]
async fn app_error_redacts_database_and_internal_details() {
    let db_err = AppError::Database(sea_orm::DbErr::Custom("SECRET SQL password=123".into()));
    let (status, json) = error_response(db_err).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(json["error"]["code"], "INTERNAL_ERROR");
    assert_eq!(json["error"]["message"], "An unexpected error occurred");
    assert!(!json.to_string().contains("SECRET SQL"));

    let internal_err = AppError::Internal("private key bytes leaked".into());
    let (status, json) = error_response(internal_err).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(json["error"]["code"], "INTERNAL_ERROR");
    assert_eq!(json["error"]["message"], "An unexpected error occurred");
    assert!(!json.to_string().contains("private key"));
}

#[tokio::test]
async fn validated_json_accepts_valid_payload() {
    let req = Request::builder()
        .method("POST")
        .uri("/validate")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            r#"{"displayName":"Alice","email":"alice@example.com"}"#,
        ))
        .unwrap();

    let (status, _, body) = common::send(validation_router(), req).await;
    assert_eq!(status, StatusCode::OK);
    let json = common::parse_json(&body);
    assert_eq!(json["displayName"], "Alice");
    assert_eq!(json["email"], "alice@example.com");
}

#[tokio::test]
async fn validated_json_rejects_malformed_json_with_400() {
    let req = Request::builder()
        .method("POST")
        .uri("/validate")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"displayName":"Alice""#))
        .unwrap();

    let (status, _, body) = common::send(validation_router(), req).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let json = common::parse_json(&body);
    assert_eq!(json["error"]["code"], "BAD_REQUEST");
}

#[tokio::test]
async fn validated_json_rejects_unknown_fields_with_400() {
    let req = Request::builder()
        .method("POST")
        .uri("/validate")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            r#"{"displayName":"Alice","email":"alice@example.com","role":"ADMIN"}"#,
        ))
        .unwrap();

    let (status, _, body) = common::send(validation_router(), req).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let json = common::parse_json(&body);
    assert_eq!(json["error"]["code"], "BAD_REQUEST");
}

#[tokio::test]
async fn validated_json_rejects_missing_content_type_with_400() {
    let req = Request::builder()
        .method("POST")
        .uri("/validate")
        .body(Body::from(
            r#"{"displayName":"Alice","email":"alice@example.com"}"#,
        ))
        .unwrap();

    let (status, _, body) = common::send(validation_router(), req).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let json = common::parse_json(&body);
    assert_eq!(json["error"]["code"], "BAD_REQUEST");
}

#[tokio::test]
async fn validated_json_returns_422_with_structured_fields() {
    let req = Request::builder()
        .method("POST")
        .uri("/validate")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"displayName":"A","email":"not-an-email"}"#))
        .unwrap();

    let (status, _, body) = common::send(validation_router(), req).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let json = common::parse_json(&body);
    assert_eq!(json["error"]["code"], "VALIDATION_FAILED");
    let fields = json["error"]["fields"].as_array().unwrap();
    assert_eq!(fields.len(), 2);
    assert!(fields.iter().any(|f| f["path"] == "display_name"
        && f["code"] == "length"
        && f["message"] == "Must be 2-20 chars"));
    assert!(fields.iter().any(|f| f["path"] == "email"
        && f["code"] == "email"
        && f["message"] == "Must be a valid email"));
}
