//! Middleware that validates or strips untrusted client `x-request-id` headers.

use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;

const MAX_REQUEST_ID_LEN: usize = 64;

fn is_valid_request_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_REQUEST_ID_LEN
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// Keeps a single well-formed ASCII `[A-Za-z0-9-]` `x-request-id` (<= 64 bytes) or strips
/// invalid/duplicate headers so `SetRequestIdLayer` generates a fresh UUID v4.
pub async fn sanitize_request_id(mut req: Request, next: Next) -> Response {
    let mut values = req.headers().get_all("x-request-id").iter();
    let keep = match (values.next(), values.next()) {
        (Some(val), None) => val.to_str().is_ok_and(is_valid_request_id),
        _ => false,
    };

    if !keep {
        req.headers_mut().remove("x-request-id");
    }

    next.run(req).await
}
