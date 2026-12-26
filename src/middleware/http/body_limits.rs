//! Named HTTP request body size limits enforced via `tower_http::limit::RequestBodyLimitLayer`.

/// Global ceiling for any HTTP request body (`1 MiB`).
pub const MAX_GLOBAL_BODY_BYTES: usize = 1024 * 1024;

/// Maximum request body size for bulk import endpoints (`512 KiB`).
pub const MAX_BULK_IMPORT_BODY_BYTES: usize = 512 * 1024;

/// Maximum request body size for rich Markdown JSON payloads such as event settings (`256 KiB`).
pub const MAX_EVENT_BODY_BYTES: usize = 256 * 1024;

/// Maximum request body size for standard JSON write endpoints (`64 KiB`).
pub const MAX_JSON_BODY_BYTES: usize = 64 * 1024;

/// Maximum request body size for body-less `POST` action endpoints (`4 KiB`).
pub const MAX_EMPTY_POST_BODY_BYTES: usize = 4 * 1024;
