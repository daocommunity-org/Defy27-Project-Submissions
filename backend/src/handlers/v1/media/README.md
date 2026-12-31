# Media Handlers (`src/handlers/v1/media`)

| File | Function | Purpose |
| :--- | :--- | :--- |
| [`extract_multipart_file.rs`](./extract_multipart_file.rs) | `extract_multipart_file` | Streams single `"file"` multipart part with immediate `413` byte cap |
| [`upload_image.rs`](./upload_image.rs) | `upload_image_handler` | Handles `POST /api/v1/media/images` (`5 MiB` file cap) |
| [`upload_video.rs`](./upload_video.rs) | `upload_video_handler` | Handles `POST /api/v1/media/videos` (`50 MiB` file cap) |
