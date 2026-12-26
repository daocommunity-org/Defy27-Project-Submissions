//! Global HTTP middleware stack (`tower-http` layers, request ID sanitization, and error formatting).

pub mod apply_layers;
pub mod error_response;
pub mod sanitize_request_id;

pub use apply_layers::apply_http_layers;
pub use error_response::format_error_response;
pub use sanitize_request_id::sanitize_request_id;
