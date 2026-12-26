//! State wrapper for [`crate::middleware::rbac::require_roles_middleware`].

use axum::extract::FromRef;

use crate::models::enums::PlatformRole;
use crate::state::AppState;

/// Configuration state passed to `axum::middleware::from_fn_with_state` for role-gated routes.
#[derive(Clone)]
pub struct RequireRolesState {
    /// Shared application state used by `AuthContext`.
    pub state: AppState,
    /// Non-empty slice of allowed platform roles for the guarded route group.
    pub allowed: &'static [PlatformRole],
}

impl RequireRolesState {
    /// Creates a new [`RequireRolesState`] for the given `allowed` roles.
    pub fn new(state: AppState, allowed: &'static [PlatformRole]) -> Self {
        Self { state, allowed }
    }
}

impl FromRef<RequireRolesState> for AppState {
    fn from_ref(cfg: &RequireRolesState) -> Self {
        cfg.state.clone()
    }
}
