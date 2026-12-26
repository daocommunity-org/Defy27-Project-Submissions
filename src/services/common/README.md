# Common Services (`src/services/common/`)

Version-agnostic business logic shared across API versions and offline CLI tools.

## Subfolders

- [`audit/`](./audit/README.md) — `record_audit` append-only audit log writer.
- [`auth/`](./auth/README.md) — `reverify_actor_role` transactional `FOR UPDATE` guard.
- [`bootstrap/`](./bootstrap/README.md) — Offline singleton root `ADMIN` bootstrap and audited rotation service (`BootstrapAdminOptions`, `BootstrapAdminOutcome`, `bootstrap_admin`).
- [`event/`](./event/README.md) — Reusable event time-window guards (`assert_event_window_open`, `assert_showcase_open`).
