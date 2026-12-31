# Media Routes (`src/routes/v1/media`)

| File | Route | Middleware |
| :--- | :--- | :--- |
| [`upload_image.rs`](./upload_image.rs) | `POST /api/v1/media/images` | `DefaultBodyLimit::disable()`, `6 MiB` limit, `require_csrf_middleware`, `Cache-Control: no-store` |
| [`upload_video.rs`](./upload_video.rs) | `POST /api/v1/media/videos` | `DefaultBodyLimit::disable()`, `52 MiB` limit, `require_csrf_middleware`, `Cache-Control: no-store` |
