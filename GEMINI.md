# Gemini Instructions — `project_submission`

Follow all project architecture, coding, and documentation rules defined in [`AGENTS.md`](./AGENTS.md).

## Key Reminders
- **Crate name**: `project_submission`
- **Layered flow**: `routes -> handlers -> services -> repositories -> models` (with `dto`, `errors`, `middleware`, `utils`).
- **Strict one item / one function per file**: Every function, enum, and struct+impl (even 10 lines) lives in its own dedicated file inside `<module_name>/mod.rs` folders; `mod.rs` only declares/re-exports submodules (zero logic/structs/queries in `mod.rs`).
- **One file per handler, one file per route**: Keep every handler in `src/handlers/v<N>/...` and every route in `src/routes/v<N>/...`.
- **Error handling & validation**: Use `AppResult<T>` / `AppError` (`src/errors/mod.rs`) for uniform JSON error envelopes (`{"error":{"code","message","fields"}}`) and `ValidatedJson<T>` (`src/middleware/validate.rs`) for `400`/`422` payload validation.
- **Router hierarchy**: `src/routes/v1/mod.rs` (`router()`) -> `src/routes/mod.rs` (`create_router(state)`) -> `src/main.rs`.
- **Minimal `main.rs`**: Only `create_router()`, `TcpListener::bind(...)`, and `axum::serve(...)` unless asked otherwise.
- **Full docs**: Keep `//!` / `///` Rustdoc comments and detailed per-folder `README.md` files across **every** `src/**` subfolder (`src/config/README.md`, `src/utils/README.md`, `src/utils/db/README.md`, `src/handlers/**/README.md`, `src/routes/**/README.md`, etc.) up to date whenever making changes in that folder.
- **Verify**: Run `cargo fmt --check && cargo check && cargo doc --no-deps` after changes.
