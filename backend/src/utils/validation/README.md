# Validation Utilities (`src/utils/validation/`)

Reusable input validation helpers shared across services and DTOs.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`collect_errors.rs`](./collect_errors.rs) | `collect_validation_errors` | Recursively flattens `validator::ValidationErrors` (field, struct, list) into `Vec<FieldError>` |
| [`http_url.rs`](./http_url.rs) | `validate_http_url` | Validates `http://` / `https://` URLs via `openidconnect::url::Url` (no credentials, whitespace, or control chars; max 2048 bytes) |
| [`https_url.rs`](./https_url.rs) | `validate_https_url` | Strict `https://`-only URL validator (max 2048 bytes, no credentials/whitespace/control chars) |
| [`youtube_url.rs`](./youtube_url.rs) | `normalize_youtube_url` | Allows `youtube.com/watch?v=`, `/shorts/`, and `youtu.be/` with exact 11-char ID; normalizes to `https://www.youtube.com/watch?v=<id>` |
| [`google_drive_url.rs`](./google_drive_url.rs) | `validate_google_drive_url` | Allows HTTPS `drive.google.com` or `docs.google.com/presentation/...` links |
| [`nullable_custom_url.rs`](./nullable_custom_url.rs) | `validate_nullable_custom_url` | Tri-state nullable `PATCH` URL validator delegating to a custom URL check function |
| [`tag_list.rs`](./tag_list.rs) | `normalize_tag_list` | Trims tag lists, enforces item/char caps, rejects NUL/blank, deduplicates case-insensitively |
| [`nullable_http_url.rs`](./nullable_http_url.rs) | `validate_nullable_http_url` | Validates tri-state `Option<Option<String>>` URL fields on `PATCH` payloads, collecting `FieldError`s |
| [`optional_http_url.rs`](./optional_http_url.rs) | `normalize_optional_http_url` | Trims optional URL fields (blank -> `None`) and maps failures to `422 VALIDATION_FAILED` |
| [`optional_text.rs`](./optional_text.rs) | `validate_optional_text` | Trims optional text fields, rejects NUL bytes, maps blank -> `None`, and caps char length |
| [`nullable_text.rs`](./nullable_text.rs) | `validate_nullable_text` | Tri-state nullable text validator for `PATCH` payloads (`omitted` / `null` / `"text"`) |
| [`pagination.rs`](./pagination.rs) | `validate_pagination` | Enforces `page >= 1`, `1 <= limit <= 100`, and `i64`-safe SQL `OFFSET` bounds |
| [`reason.rs`](./reason.rs) | `validate_reason` | Trims audited operator `reason` strings and enforces `1..=500` chars without NUL bytes |
| [`role_sponsor.rs`](./role_sponsor.rs) | `validate_role_and_sponsor` | Rejects `ADMIN` target role and enforces `sponsorId` iff `role == SPONSOR` |
| [`track_sponsor.rs`](./track_sponsor.rs) | `validate_track_kind_and_sponsor` | Enforces `MAIN` => `sponsorId` is `None` and `SPONSOR` => `sponsorId` is `Some` |
| [`trimmed_required.rs`](./trimmed_required.rs) | `validate_trimmed_required` | Trims optional string fields, rejects NUL bytes (`\0`), and enforces `1..=max_chars` |
