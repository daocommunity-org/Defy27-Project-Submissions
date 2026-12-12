# Middleware (`src/middleware/`)

Axum request extractors and security guards.

## Subfolders & Files

- [`mod.rs`](./mod.rs) — Exports `auth` and `validate`.
- [`auth/`](./auth/README.md) — `AuthContext` session extractor and `verify_csrf_and_origin` CSRF/Origin guard.
- [`validate.rs`](./validate.rs) — `ValidatedJson<T>` (`FromRequest<S, Rejection = AppError>`): Deserializes JSON (`400 BAD_REQUEST` on syntax/unknown-field errors) and runs `validator::Validate` (`422 VALIDATION_FAILED` with structured `fields[]`).
