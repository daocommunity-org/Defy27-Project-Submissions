# Handlers (`src/handlers/`)

This directory contains all HTTP request handler functions for the `project_submission` crate, organized by API version.

## Architecture & Responsibility

- **Crate Export**: `src/lib.rs` exports `pub mod handlers;` so handlers are accessible internally via `crate::handlers::...` and externally via `project_submission::handlers::...`.
- **Module Entry (`src/handlers/mod.rs`)**: Exposes versioned handler modules:
  - `pub mod v1;` — API v1 handlers ([`v1/README.md`](./v1/README.md))
- **Separation of Concerns**:
  - Handlers **only** handle HTTP concerns: extracting request data (path params, query params, headers, JSON bodies, application state), invoking domain/service logic, and mapping results into HTTP responses (`StatusCode`, `Json`, plain text, etc.).
  - Route registration and path mapping do **not** live here; they live in [`src/routes/`](../routes/README.md).
  - Every endpoint handler lives in its own dedicated file under its version directory (e.g., `src/handlers/v1/root.rs`, `src/handlers/v1/health.rs`).

## Adding a New Handler

1. Create a new file under the appropriate version folder, e.g. `src/handlers/v1/<resource>.rs`.
2. Add module-level (`//!`) and function-level (`///`) Rust doc comments describing inputs, expected request format, and exact response status/body.
3. Export the module in `src/handlers/v1/mod.rs` (`pub mod <resource>;`).
4. Wire it into a matching route file under `src/routes/v1/<resource>.rs`.
5. Document the handler's signature, inputs, outputs, and example response in `src/handlers/v1/README.md`.
