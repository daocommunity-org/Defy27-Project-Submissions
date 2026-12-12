# Errors (`src/errors/`)

Centralized HTTP/domain error handling for `project_submission`.

## Files

- [`mod.rs`](./mod.rs) — Lean module entry re-exporting `AppError`, `AppResult`, and `FieldError`.
- [`app_error.rs`](./app_error.rs) — Defines `AppError` enum and `AppResult<T>` alias.
- [`field_error.rs`](./field_error.rs) — Defines `FieldError`.
- [`into_response.rs`](./into_response.rs) — Implements `IntoResponse` for `AppError` and the JSON error envelope.

## Standard JSON Error Envelope

Every `4xx`/`5xx` response from `AppError::into_response()` serializes as:

```json
{
  "error": {
    "code": "VALIDATION_FAILED",
    "message": "Request validation failed",
    "fields": [
      {
        "path": "displayName",
        "code": "length",
        "message": "Must be between 1 and 100 characters"
      }
    ]
  }
}
```

(`fields` is omitted when empty. `Database` and `Internal` errors map to `500 INTERNAL_ERROR` with a generic message so internal/SQL details are never leaked.)
