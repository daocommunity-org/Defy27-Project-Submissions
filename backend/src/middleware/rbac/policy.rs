//! Pure role-hierarchy policy helpers for RBAC authorization decisions.

use crate::errors::{AppError, AppResult};
use crate::models::enums::PlatformRole;

/// Stateless RBAC policy helpers shared across middleware, handlers, and services.
pub struct RolePolicy;

impl RolePolicy {
    /// Returns `true` when `role` is staff (`ADMIN` or `OC`).
    pub fn is_staff(role: PlatformRole) -> bool {
        matches!(role, PlatformRole::Admin | PlatformRole::Oc)
    }

    /// Returns `true` when `actor` may create, edit, revoke, or restore an allowlist entry with `target` role.
    ///
    /// - `ADMIN` may manage `PARTICIPANT`, `SPONSOR`, and `OC` (never `ADMIN` via HTTP API).
    /// - `OC` may manage `PARTICIPANT` and `SPONSOR` only.
    pub fn can_manage_target_role(actor: PlatformRole, target: PlatformRole) -> bool {
        matches!(
            (actor, target),
            (
                PlatformRole::Admin,
                PlatformRole::Participant | PlatformRole::Sponsor | PlatformRole::Oc,
            ) | (
                PlatformRole::Oc,
                PlatformRole::Participant | PlatformRole::Sponsor
            )
        )
    }

    /// Returns `true` when `actor` may view allowlist entries with `target` role.
    pub fn can_view_role(actor: PlatformRole, target: PlatformRole) -> bool {
        Self::can_manage_target_role(actor, target)
    }

    /// Enforces [`Self::can_manage_target_role`], returning `403 FORBIDDEN` when disallowed.
    pub fn ensure_can_manage_target(actor: PlatformRole, target: PlatformRole) -> AppResult<()> {
        if Self::can_manage_target_role(actor, target) {
            Ok(())
        } else {
            Err(AppError::Forbidden(format!(
                "role `{actor:?}` cannot manage target role `{target:?}`"
            )))
        }
    }

    /// Enforces [`Self::can_view_role`], returning `403 FORBIDDEN` when disallowed.
    pub fn ensure_can_view_role(actor: PlatformRole, target: PlatformRole) -> AppResult<()> {
        if Self::can_view_role(actor, target) {
            Ok(())
        } else {
            Err(AppError::Forbidden(format!(
                "role `{actor:?}` cannot view target role `{target:?}`"
            )))
        }
    }
}
