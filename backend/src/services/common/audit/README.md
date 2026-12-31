# Audit Service (`src/services/common/audit/`)

Shared append-only audit trail writer used inside database transactions.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`record.rs`](./record.rs) | `record_audit` | Writes an immutable `audit_logs` entry inside the caller's transaction/connection |
