# Request Extractors (`src/middleware/extractors/`)

Fail-closed Axum request extractors converting rejections into `AppError`.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`validated_json.rs`](./validated_json.rs) | `ValidatedJson<T>` | Deserializes JSON (`400` or `413` on streaming limit) and recursively validates via `utils::validation::collect_validation_errors` (`422` with `fields[]`) |
| [`validated_multipart.rs`](./validated_multipart.rs) | `ValidatedMultipart` | Wraps Axum `Multipart` so missing/invalid boundaries return a `400` JSON `ErrorEnvelope` |
| [`validated_path.rs`](./validated_path.rs) | `ValidatedPath<T>` | Maps `PathRejection` to fail-closed `AppError::BadRequest` |
| [`validated_query.rs`](./validated_query.rs) | `ValidatedQuery<T>` | Maps `QueryRejection` to `400 BAD_REQUEST` and runs `validator::Validate` (`422 VALIDATION_FAILED` with `fields[]`) |
