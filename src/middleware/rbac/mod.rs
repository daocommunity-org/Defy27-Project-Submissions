//! Role-based access control (RBAC) policy helpers, middleware guards, and typed extractors.

pub mod admin_user;
pub mod check_roles;
pub mod oc_or_admin_user;
pub mod participant_user;
pub mod policy;
pub mod require_admin;
pub mod require_oc_or_admin;
pub mod require_participant;
pub mod require_roles;
pub mod require_roles_state;
pub mod require_sponsor;
pub mod sponsor_user;

pub use admin_user::AdminUser;
pub use check_roles::check_roles;
pub use oc_or_admin_user::OcOrAdminUser;
pub use participant_user::ParticipantUser;
pub use policy::RolePolicy;
pub use require_admin::require_admin_middleware;
pub use require_oc_or_admin::require_oc_or_admin_middleware;
pub use require_participant::require_participant_middleware;
pub use require_roles::require_roles_middleware;
pub use require_roles_state::RequireRolesState;
pub use require_sponsor::require_sponsor_middleware;
pub use sponsor_user::SponsorUser;
