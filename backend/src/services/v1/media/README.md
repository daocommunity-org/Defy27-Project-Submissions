# Media Services (`src/services/v1/media`)

| File | Function | Purpose |
| :--- | :--- | :--- |
| [`upload.rs`](./upload.rs) | `upload_media` | Fails closed `503` when unconfigured, validates magic bytes, builds safe UUID key, uploads to R2/S3 |
