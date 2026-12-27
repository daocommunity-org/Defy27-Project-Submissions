# Validation Utilities (`src/utils/validation/`)

Reusable input validation helpers shared across services and DTOs.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`collect_errors.rs`](./collect_errors.rs) | `collect_validation_errors` | Recursively flattens `validator::ValidationErrors` (field, struct, list) into `Vec<FieldError>` |
| [`http_url.rs`](./http_url.rs) | `validate_http_url` | Validates `http://` / `https://` URLs via `openidconnect::url::Url` (no credentials, whitespace, or control chars; max 2048 bytes) |
| [`nullable_http_url.rs`](./nullable_http_url.rs) | `validate_nullable_http_url` | Validates tri-state `Option<Option<String>>` URL fields on `PATCH` payloads, collecting `FieldError`s |
| [`optional_http_url.rs`](./optional_http_url.rs) | `normalize_optional_http_url` | Trims optional URL fields (blank -> `None`) and maps failures to `422 VALIDATION_FAILED` |
| [`optional_text.rs`](./optional_text.rs) | `validate_optional_text` | Trims optional text fields, rejects NUL bytes, maps blank -> `None`, and caps char length |
| [`nullable_text.rs`](./nullable_text.rs) | `validate_nullable_text` | Tri-state nullable text validator for `PATCH` payloads (`omitted` / `null` / `"text"`) |
| [`pagination.rs`](./pagination.rs) | `validate_pagination` | Enforces `page >= 1`, `1 <= limit <= 100`, and `i64`-safe SQL `OFFSET` bounds |
| [`role_sponsor.rs`](./role_sponsor.rs) | `validate_role_and_sponsor` | Rejects `ADMIN` target role and enforces `sponsorId` iff `role == SPONSOR` |
| [`track_sponsor.rs`](./track_sponsor.rs) | `validate_track_kind_and_sponsor` | Enforces `MAIN` => `sponsorId` is `None` and `SPONSOR` => `sponsorId` is `Some` |
| [`trimmed_required.rs`](./trimmed_required.rs) | `validate_trimmed_required` | Trims optional string fields, rejects NUL bytes (`\0`), and enforces `1..=max_chars` |
