//! Environment-aware error response formatting middleware (`APP_ENV`).

use axum::Json;
use axum::extract::{Request, State};
use axum::http::header::CONTENT_LENGTH;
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

/// Rewrites `AppError` responses with `requestId` and selects generic safe messages in
/// [`AppEnv::Production`] or detailed diagnostic messages in [`AppEnv::Development`].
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
    let Some(ctx) = response.extensions_mut().remove::<DevErrorContext>() else {
        return response;
    };

    let message = match state.config.app_env {
        AppEnv::Development => ctx.dev_message.as_str(),
        AppEnv::Production => ctx.safe_message,
    };

    let mut headers = response.headers().clone();
    headers.remove(CONTENT_LENGTH);

    let envelope = ErrorEnvelope {
        error: ErrorBody {
            code: ctx.code,
            message,
            fields: &ctx.fields,
            request_id: request_id.as_deref(),
        },
    };

    (ctx.status, headers, Json(envelope)).into_response()
}
