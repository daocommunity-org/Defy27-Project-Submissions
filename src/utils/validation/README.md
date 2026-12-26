# Validation Utilities (`src/utils/validation/`)

Reusable input validation helpers shared across services.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`http_url.rs`](./http_url.rs) | `validate_http_url` | Validates `http://` / `https://` URLs via `openidconnect::url::Url` (no credentials, whitespace, or control chars; max 2048 bytes) |
