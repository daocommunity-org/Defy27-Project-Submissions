# Shared Auth Services (`src/services/common/auth/`)

Version-agnostic authentication helpers shared across API versions.

| File | Export | Description |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`reverify_actor.rs`](./reverify_actor.rs) | `reverify_actor_role` | Locks the actor's allowlist/admin row (`FOR UPDATE`), checks dual-role exclusivity, sponsor linkage, and allowed roles inside write transactions |
