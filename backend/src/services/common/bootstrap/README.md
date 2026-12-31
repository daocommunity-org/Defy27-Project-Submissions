# Bootstrap Admin Service (`src/services/common/bootstrap/`)

Offline singleton root `ADMIN` seed and audited rotation logic consumed by `src/bin/bootstrap_admin.rs`.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`options.rs`](./options.rs) | `BootstrapAdminOptions` | Input options (`email`, `rotate`, `reason`) |
| [`outcome.rs`](./outcome.rs) | `BootstrapAdminOutcome` | Result enum (`Created`, `AlreadyConfigured`, `Rotated`) |
| [`run.rs`](./run.rs) | `bootstrap_admin` | Transactional bootstrap/rotation guarded by exclusive `727_002` advisory lock |
