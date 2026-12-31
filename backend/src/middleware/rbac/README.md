# RBAC Middleware & Extractors (`src/middleware/rbac/`)

Reusable role-based access control (RBAC) policy helpers, Axum route middleware, and typed handler extractors.

## Files

| File | Exports | Responsibility |
| :--- | :--- | :--- |
| [`mod.rs`](./mod.rs) | re-exports | Lean module entry point |
| [`policy.rs`](./policy.rs) | `RolePolicy` | Pure role-hierarchy checks (`is_staff`, `can_manage_target_role`, `can_view_role`, `ensure_can_manage_target`, `ensure_can_view_role`) |
| [`require_roles_state.rs`](./require_roles_state.rs) | `RequireRolesState` | State wrapper holding `AppState` and allowed `PlatformRole` slice (`FromRef` -> `AppState`) |
| [`require_roles.rs`](./require_roles.rs) | `require_roles_middleware` | Route-level middleware enforcing `cfg.allowed` roles via `check_roles` |
| [`check_roles.rs`](./check_roles.rs) | `check_roles` | Core role check verifying role membership (plus `sponsor_id` presence for `SPONSOR`) and caching `AuthContext` in request extensions |
| [`require_admin.rs`](./require_admin.rs) | `require_admin_middleware` | Route guard restricted to the singleton root `ADMIN` |
| [`require_oc_or_admin.rs`](./require_oc_or_admin.rs) | `require_oc_or_admin_middleware` | Route guard allowing `ADMIN` and `OC` staff |
| [`require_sponsor.rs`](./require_sponsor.rs) | `require_sponsor_middleware` | Route guard restricted to `SPONSOR` accounts with a linked `sponsor_id` |
| [`require_participant.rs`](./require_participant.rs) | `require_participant_middleware` | Route guard restricted to `PARTICIPANT` accounts |
| [`admin_user.rs`](./admin_user.rs) | `AdminUser` | Typed `FromRequestParts` extractor requiring `ADMIN` |
| [`oc_or_admin_user.rs`](./oc_or_admin_user.rs) | `OcOrAdminUser` | Typed `FromRequestParts` extractor requiring `OC` or `ADMIN` |
| [`sponsor_user.rs`](./sponsor_user.rs) | `SponsorUser` | Typed `FromRequestParts` extractor requiring `SPONSOR` and exposing `sponsor_id: Uuid` |
| [`participant_user.rs`](./participant_user.rs) | `ParticipantUser` | Typed `FromRequestParts` extractor requiring `PARTICIPANT` |
