# Errors (`src/errors/`)

Centralized, fail-closed HTTP/domain error handling for `project_submission`.

## Files

- [`mod.rs`](./mod.rs) — Lean module entry re-exporting `AppError`, `AppResult`, `DevErrorContext`, `ErrorBody`, `ErrorEnvelope`, and `FieldError`.
- [`app_error.rs`](./app_error.rs) — Defines `AppError` enum and `AppResult<T>` alias.
- [`dev_error_context.rs`](./dev_error_context.rs) — Defines `DevErrorContext` attached to response extensions for environment-aware formatting.
- [`envelope.rs`](./envelope.rs) — Defines shared `ErrorEnvelope` and `ErrorBody` JSON response wrappers (reused by `into_response.rs` and `middleware/http/error_response.rs`).
- [`field_error.rs`](./field_error.rs) — Defines `FieldError`.
- [`into_response.rs`](./into_response.rs) — Implements `IntoResponse` for `AppError`: always serializes the safe generic production envelope by default (fail-closed) and attaches `DevErrorContext` so `format_error_response` middleware can emit diagnostic messages when `APP_ENV=development`.

## Standard JSON Error Envelope

```json
{
  "error": {
    "code": "VALIDATION_FAILED",
    "message": "Request validation failed",
    "fields": [
      {
        "path": "display_name",
        "code": "length",
        "message": "Must be between 1 and 100 characters"
      }
    ],
    "requestId": "9f8c2a1b-4d3e-4f5a-8b6c-1d2e3f4a5b6c"
  }
}
```

- `fields` is omitted when empty; `requestId` is attached by `format_error_response` from `X-Request-Id`.
- In `APP_ENV=production` (default), `message` is always generic and never leaks SQL, internal errors, JSON parser internals, or exact CSRF/auth failure reasons.
- In `APP_ENV=development`, `message` exposes the clear diagnostic message to speed up local debugging.
