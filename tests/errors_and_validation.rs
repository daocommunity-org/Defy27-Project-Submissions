//! Integration tests for fail-closed `AppError` envelopes, `APP_ENV` formatting, and `ValidatedJson<T>`.

mod common;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use project_submission::config::AppEnv;
use project_submission::errors::{AppError, FieldError};
use project_submission::middleware::extractors::ValidatedJson;
use project_submission::middleware::http::apply_http_layers;
use project_submission::state::AppState;
use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Debug, Deserialize, Serialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NestedLinks {
    #[validate(url(message = "Must be a valid URL"))]
    website: String,
}

#[derive(Debug, Deserialize, Serialize, Validate)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SamplePayload {
    #[validate(length(min = 2, max = 20, message = "Must be 2-20 chars"))]
    display_name: String,
    #[validate(email(message = "Must be a valid email"))]
    email: String,
    #[validate(nested)]
    links: Option<NestedLinks>,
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
async fn app_error_into_response_fails_closed_with_safe_production_messages() {
    let cases = vec![
        (
            AppError::BadRequest("detailed serde parse error".into()),
            StatusCode::BAD_REQUEST,
            "BAD_REQUEST",
            "Invalid request payload",
        ),
        (
            AppError::Unauthenticated,
            StatusCode::UNAUTHORIZED,
            "UNAUTHENTICATED",
            "Authentication required",
        ),
        (
            AppError::Forbidden("secret role check detail".into()),
            StatusCode::FORBIDDEN,
            "FORBIDDEN",
            "Access denied",
        ),
        (
            AppError::CsrfInvalid("Missing Origin or Referer header".into()),
            StatusCode::FORBIDDEN,
            "CSRF_INVALID",
            "Request blocked by security policy",
        ),
        (
            AppError::DeadlinePassed("closed at 12:00 UTC".into()),
            StatusCode::FORBIDDEN,
            "DEADLINE_PASSED",
            "Submission window is closed",
        ),
        (
            AppError::NotFound("row uuid=123 missing".into()),
            StatusCode::NOT_FOUND,
            "NOT_FOUND",
            "Resource not found",
        ),
        (
            AppError::Conflict("unique constraint idx_users_email_lower".into()),
            StatusCode::CONFLICT,
            "CONFLICT",
            "Resource conflict",
        ),
        (
            AppError::RevisionConflict("expected 4 got 3".into()),
            StatusCode::CONFLICT,
            "REVISION_CONFLICT",
            "Resource has been modified; refresh and retry",
        ),
        (
            AppError::PayloadTooLarge("max 1 MiB".into()),
            StatusCode::PAYLOAD_TOO_LARGE,
            "PAYLOAD_TOO_LARGE",
            "Request payload exceeds maximum allowed size",
        ),
        (
            AppError::PreconditionRequired("If-Match header absent".into()),
            StatusCode::PRECONDITION_REQUIRED,
            "PRECONDITION_REQUIRED",
            "Missing required precondition header",
        ),
        (
            AppError::RateLimited("60 req/min exceeded".into()),
            StatusCode::TOO_MANY_REQUESTS,
            "RATE_LIMITED",
            "Too many requests; please try again later",
        ),
        (
            AppError::ServiceUnavailable("Google OIDC unreachable".into()),
            StatusCode::SERVICE_UNAVAILABLE,
            "SERVICE_UNAVAILABLE",
            "Service temporarily unavailable",
        ),
    ];

    for (err, expected_status, expected_code, expected_safe_msg) in cases {
        let (status, json) = error_response(err).await;
        assert_eq!(status, expected_status);
        assert_eq!(json["error"]["code"], expected_code);
        assert_eq!(json["error"]["message"], expected_safe_msg);
        assert!(json["error"].get("fields").is_none());
    }
}

#[tokio::test]
async fn error_middleware_redacts_in_production_and_shows_details_in_development() {
    let (db, _) = common::setup_test_db().await;

    let prod_state = AppState::new(db.clone(), common::test_config_with_env(AppEnv::Production));
    let dev_state = AppState::new(db, common::test_config_with_env(AppEnv::Development));

    let raw = Router::new()
        .route(
            "/bad",
            get(|| async { AppError::BadRequest("missing field `foo` at line 1".into()) }),
        )
        .route(
            "/db",
            get(|| async {
                AppError::Database(sea_orm::DbErr::Custom("SECRET SQL password=123".into()))
            }),
        );

    let prod_app = apply_http_layers(raw.clone(), prod_state);
    let dev_app = apply_http_layers(raw, dev_state);

    // Production hides parse/SQL details and attaches requestId.
    let req = Request::builder().uri("/bad").body(Body::empty()).unwrap();
    let (status, headers, body) = common::send(prod_app.clone(), req).await;
    let json = common::parse_json(&body);
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["message"], "Invalid request payload");
    assert_eq!(
        json["error"]["requestId"],
        headers.get("x-request-id").unwrap().to_str().unwrap()
    );

    let req = Request::builder().uri("/db").body(Body::empty()).unwrap();
    let (status, _, body) = common::send(prod_app, req).await;
    let json = common::parse_json(&body);
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(json["error"]["message"], "An unexpected error occurred");
    assert!(!body.contains("SECRET SQL"));

    // Development exposes clear diagnostic messages and attaches requestId.
    let req = Request::builder().uri("/bad").body(Body::empty()).unwrap();
    let (status, headers, body) = common::send(dev_app.clone(), req).await;
    let json = common::parse_json(&body);
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json["error"]["message"], "missing field `foo` at line 1");
    assert_eq!(
        json["error"]["requestId"],
        headers.get("x-request-id").unwrap().to_str().unwrap()
    );

    let req = Request::builder().uri("/db").body(Body::empty()).unwrap();
    let (status, _, body) = common::send(dev_app, req).await;
    let json = common::parse_json(&body);
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(
        json["error"]["message"]
            .as_str()
            .unwrap()
            .contains("SECRET SQL")
    );
}

#[tokio::test]
async fn app_error_includes_fields_on_validation_failed() {
    let err = AppError::ValidationFailed {
        message: "Request validation failed".into(),
        fields: vec![FieldError {
            path: "display_name".into(),
            code: "length".into(),
            message: "Must be 2-20 chars".into(),
        }],
    };
    let (status, json) = error_response(err).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(json["error"]["code"], "VALIDATION_FAILED");
    assert_eq!(json["error"]["fields"].as_array().unwrap().len(), 1);
    assert_eq!(json["error"]["fields"][0]["path"], "display_name");
    assert_eq!(json["error"]["fields"][0]["code"], "length");
    assert_eq!(json["error"]["fields"][0]["message"], "Must be 2-20 chars");
}

#[tokio::test]
async fn validated_json_accepts_valid_payload() {
    let req = Request::builder()
        .method("POST")
        .uri("/validate")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            r#"{"displayName":"Alice","email":"alice@example.com","links":{"website":"https://example.com"}}"#,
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
async fn validated_json_returns_422_with_recursive_nested_fields() {
    let req = Request::builder()
        .method("POST")
        .uri("/validate")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            r#"{"displayName":"A","email":"not-an-email","links":{"website":"not-a-url"}}"#,
        ))
        .unwrap();

    let (status, _, body) = common::send(validation_router(), req).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let json = common::parse_json(&body);
    assert_eq!(json["error"]["code"], "VALIDATION_FAILED");
    let fields = json["error"]["fields"].as_array().unwrap();
    assert_eq!(fields.len(), 3);
    assert!(fields.iter().any(|f| f["path"] == "display_name"
        && f["code"] == "length"
        && f["message"] == "Must be 2-20 chars"));
    assert!(fields.iter().any(|f| f["path"] == "email"
        && f["code"] == "email"
        && f["message"] == "Must be a valid email"));
    assert!(fields.iter().any(|f| f["path"] == "links.website"
        && f["code"] == "url"
        && f["message"] == "Must be a valid URL"));
}

#[tokio::test]
async fn validated_json_400_redacts_serde_details_in_production() {
    let (db, _) = common::setup_test_db().await;
    let prod_app = apply_http_layers(
        validation_router(),
        AppState::new(db.clone(), common::test_config_with_env(AppEnv::Production)),
    );
    let dev_app = apply_http_layers(
        validation_router(),
        AppState::new(db, common::test_config_with_env(AppEnv::Development)),
    );

    let payload = r#"{"displayName":"Alice","email":"alice@example.com","role":"ADMIN"}"#;

    let req = Request::builder()
        .method("POST")
        .uri("/validate")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(payload))
        .unwrap();
    let (status, _, body) = common::send(prod_app, req).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let json = common::parse_json(&body);
    assert_eq!(json["error"]["code"], "BAD_REQUEST");
    assert_eq!(json["error"]["message"], "Invalid request payload");
    assert!(!body.contains("unknown field"));

    let req = Request::builder()
        .method("POST")
        .uri("/validate")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(payload))
        .unwrap();
    let (status, _, body) = common::send(dev_app, req).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let json = common::parse_json(&body);
    assert_eq!(json["error"]["code"], "BAD_REQUEST");
    assert!(
        json["error"]["message"]
            .as_str()
            .unwrap()
            .contains("unknown field")
    );
}

#[tokio::test]
async fn validated_json_collects_nested_list_validation_errors() {
    #[derive(Debug, Deserialize, Validate)]
    #[serde(rename_all = "camelCase", deny_unknown_fields)]
    struct ListPayload {
        #[validate(nested)]
        items: Vec<NestedLinks>,
    }

    async fn echo_list(ValidatedJson(_): ValidatedJson<ListPayload>) -> impl IntoResponse {
        StatusCode::OK
    }

    let app = Router::new().route("/list", post(echo_list));
    let req = Request::builder()
        .method("POST")
        .uri("/list")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            r#"{"items":[{"website":"https://example.com"},{"website":"not-a-url"}]}"#,
        ))
        .unwrap();

    let (status, _, body) = common::send(app, req).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let json = common::parse_json(&body);
    let fields = json["error"]["fields"].as_array().unwrap();
    assert_eq!(fields.len(), 1);
    assert_eq!(fields[0]["path"], "items[1].website");
    assert_eq!(fields[0]["code"], "url");
}
