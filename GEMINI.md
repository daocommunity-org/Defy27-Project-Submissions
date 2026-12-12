# Gemini Instructions — `project_submission`

Follow all project architecture, coding, and documentation rules defined in [`AGENTS.md`](./AGENTS.md).

## Key Reminders
- **Crate name**: `project_submission`
- **One file per handler, one file per route**: Keep every handler in `src/handlers/v<N>/<name>.rs` and every route in `src/routes/v<N>/<name>.rs`.
- **Router hierarchy**: `src/routes/v1/mod.rs` (`router()`) -> `src/routes/mod.rs` (`create_router()`) -> `src/main.rs`.
- **Minimal `main.rs`**: Only `create_router()`, `TcpListener::bind(...)`, and `axum::serve(...)` unless asked otherwise.
- **Full docs**: Keep `//!` / `///` Rustdoc comments and detailed per-folder `README.md` files across **every** `src/**` subfolder (`src/config/README.md`, `src/utils/README.md`, `src/utils/db/README.md`, `src/handlers/**/README.md`, `src/routes/**/README.md`, etc.) up to date whenever making changes in that folder.
- **Verify**: Run `cargo fmt --check && cargo check && cargo doc --no-deps` after changes.
