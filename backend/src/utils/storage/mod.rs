//! S3-compatible object storage (Cloudflare R2 / MinIO) and strict magic-byte validation.

pub mod media_kind;
pub mod s3_client;
pub mod sniff_media;

pub use media_kind::{MAX_IMAGE_UPLOAD_BYTES, MAX_VIDEO_UPLOAD_BYTES, MediaKind, ValidatedMedia};
pub use s3_client::StorageClient;
pub use sniff_media::{sniff_and_validate_media, sniff_and_validate_media_with_options};
