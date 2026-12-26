//! Fail-closed Axum request extractors (`ValidatedJson`, `ValidatedQuery`, `ValidatedPath`, `ValidatedMultipart`).

pub mod validated_json;
pub mod validated_multipart;
pub mod validated_path;
pub mod validated_query;

pub use validated_json::ValidatedJson;
pub use validated_multipart::ValidatedMultipart;
pub use validated_path::ValidatedPath;
pub use validated_query::ValidatedQuery;
