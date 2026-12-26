# Audit Repository (`src/repositories/audit/`)

Append-only persistence helpers for `audit_logs`.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`insert.rs`](./insert.rs) | `insert_audit_log` | Inserts an immutable `audit_logs` record inside the caller's connection/transaction |
