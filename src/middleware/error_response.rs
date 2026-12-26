//! Environment-aware error response formatting middleware (`APP_ENV`).

use axum::Json;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::config::AppEnv;
use crate::errors::{DevErrorContext, FieldError};
use crate::state::AppState;

#[derive(Serialize)]
struct ErrorEnvelope<'a> {
    error: ErrorBody<'a>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ErrorBody<'a> {
    code: &'a str,
    message: &'a str,
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    fields: &'a [FieldError],
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<&'a str>,
}

/// Rewrites `AppError` responses and bare framework `404`/`405`/`408`/`413` responses with
/// `requestId`, selecting generic safe messages in [`AppEnv::Production`] or detailed diagnostic
/// messages in [`AppEnv::Development`].
pub async fn format_error_response(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let request_id = req
        .headers()
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);

    let mut response = next.run(req).await;
    if let Some(ctx) = response.extensions_mut().remove::<DevErrorContext>() {
        let message = match state.config.app_env {
            AppEnv::Development => ctx.dev_message.as_str(),
            AppEnv::Production => ctx.safe_message,
        };

        let mut headers = response.headers().clone();
        headers.remove(CONTENT_LENGTH);
        headers.remove(CONTENT_TYPE);

        let envelope = ErrorEnvelope {
            error: ErrorBody {
                code: ctx.code,
                message,
                fields: &ctx.fields,
                request_id: request_id.as_deref(),
            },
        };

        return (ctx.status, headers, Json(envelope)).into_response();
    }

    let is_json = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|ct| ct.contains("application/json"));
    if is_json {
        return response;
    }

    let status = response.status();
    let (code, message) = match status {
        StatusCode::NOT_FOUND => ("NOT_FOUND", "Resource not found"),
        StatusCode::METHOD_NOT_ALLOWED => ("METHOD_NOT_ALLOWED", "Method not allowed"),
        StatusCode::REQUEST_TIMEOUT => ("REQUEST_TIMEOUT", "Request timed out"),
        StatusCode::PAYLOAD_TOO_LARGE => (
            "PAYLOAD_TOO_LARGE",
            "Request payload exceeds maximum allowed size",
        ),
        _ => return response,
    };

    let mut headers = response.headers().clone();
    headers.remove(CONTENT_LENGTH);
    headers.remove(CONTENT_TYPE);

    let envelope = ErrorEnvelope {
        error: ErrorBody {
            code,
            message,
            fields: &[],
            request_id: request_id.as_deref(),
        },
    };

    (status, headers, Json(envelope)).into_response()
}
