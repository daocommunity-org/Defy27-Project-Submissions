# Audit Service (`src/services/audit/`)

Shared audit trail helpers used by privileged write services and offline CLI commands.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`record.rs`](./record.rs) | `record_audit` | Writes an append-only `audit_logs` record inside the active DB transaction |
