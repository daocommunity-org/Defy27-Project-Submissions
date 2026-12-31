//! Streaming multipart single-file extractor enforcing strict byte caps and field hygiene.

use axum::extract::Multipart;
use axum::http::StatusCode;

use crate::errors::{AppError, AppResult, FieldError};

fn map_multipart_error(
    err: axum::extract::multipart::MultipartError,
    max_bytes: usize,
) -> AppError {
    match err.status() {
        StatusCode::PAYLOAD_TOO_LARGE => AppError::PayloadTooLarge(format!(
            "upload exceeds maximum allowed size of {max_bytes} bytes"
        )),
        status if status.is_server_error() => {
            AppError::Internal(format!("multipart stream error: {err}"))
        }
        _ => AppError::BadRequest(format!("invalid multipart payload: {err}")),
    }
}

/// Reads exactly one `"file"` part from `multipart` while enforcing `max_bytes`
/// during streaming (never buffers unbounded data before rejecting with `413`).
pub async fn extract_multipart_file(
    mut multipart: Multipart,
    max_bytes: usize,
) -> AppResult<Vec<u8>> {
    let mut file_bytes: Option<Vec<u8>> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| map_multipart_error(err, max_bytes))?
    {
        let name = field.name().unwrap_or_default();
        if name != "file" {
            return Err(AppError::BadRequest(
                "only a single 'file' multipart field is allowed".to_string(),
            ));
        }
        if file_bytes.is_some() {
            return Err(AppError::BadRequest(
                "duplicate 'file' multipart field".to_string(),
            ));
        }

        let mut buf = Vec::new();
        let mut field = field;
        while let Some(chunk) = field
            .chunk()
            .await
            .map_err(|err| map_multipart_error(err, max_bytes))?
        {
            if buf.len().saturating_add(chunk.len()) > max_bytes {
                return Err(AppError::PayloadTooLarge(format!(
                    "upload exceeds maximum allowed size of {max_bytes} bytes"
                )));
            }
            buf.extend_from_slice(&chunk);
        }

        file_bytes = Some(buf);
    }

    file_bytes.ok_or_else(|| AppError::ValidationFailed {
        message: "Missing required 'file' field".to_string(),
        fields: vec![FieldError {
            path: "file".to_string(),
            code: "required".to_string(),
            message: "Multipart field 'file' is required".to_string(),
        }],
    })
}
