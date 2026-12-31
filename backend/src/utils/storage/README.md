# Object Storage & Media Validation (`src/utils/storage/`)

S3-compatible object storage client (MinIO locally, Cloudflare R2 in production) and strict magic-byte validation for uploaded images and videos.

| File | Export | Purpose |
| :--- | :--- | :--- |
| [`media_kind.rs`](./media_kind.rs) | `MediaKind`, `ValidatedMedia`, `MAX_IMAGE_UPLOAD_BYTES`, `MAX_VIDEO_UPLOAD_BYTES` | Media category enum, verified payload struct, and `5 MiB` / `50 MiB` limits |
| [`sniff_media.rs`](./sniff_media.rs) | `sniff_and_validate_media`, `sniff_and_validate_media_with_options` | Strict magic-byte sniffing (PNG/JPEG/WebP or optional WebP-only via `MEDIA_IMAGES_WEBP_ONLY`, MP4/WebM); ignores client `Content-Type` and filename |
| [`s3_client.rs`](./s3_client.rs) | `StorageClient` | Cloneable `aws-sdk-s3` client (`put_object`, `delete_object`, `ensure_bucket_exists`) |
