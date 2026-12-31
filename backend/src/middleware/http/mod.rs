//! Global HTTP middleware stack (`tower-http` layers, body limits, request ID sanitization, and error formatting).

pub mod apply_layers;
pub mod body_limits;
pub mod error_response;
pub mod load_shed;
pub mod sanitize_request_id;
pub mod shutdown_signal;

pub use apply_layers::{apply_http_layers, apply_http_layers_with_body_limit};
pub use body_limits::{
    MAX_BULK_IMPORT_BODY_BYTES, MAX_EMPTY_POST_BODY_BYTES, MAX_EVENT_BODY_BYTES,
    MAX_GLOBAL_BODY_BYTES, MAX_IMAGE_UPLOAD_BODY_BYTES, MAX_JSON_BODY_BYTES,
    MAX_VIDEO_UPLOAD_BODY_BYTES,
};
pub use error_response::format_error_response;
pub use load_shed::load_shed_middleware;
pub use sanitize_request_id::sanitize_request_id;
pub use shutdown_signal::shutdown_signal;
