//! Auth, allowlist, identity, and session database repository modules.

pub mod allowlist;
pub mod identities;
pub mod oauth_attempts;
pub mod sessions;
pub mod users;

pub use allowlist::{
    bind_admin_user, bind_allowlist_user, find_active_admin_allowlist,
    find_active_admin_by_user_id, find_active_allowlist, find_active_allowlist_by_id,
    find_active_allowlist_by_user_id,
};
pub use identities::{find_identity, insert_identity};
pub use oauth_attempts::{consume_oauth_attempt, insert_oauth_attempt};
pub use sessions::{
    find_active_session_by_hash, insert_session, revoke_all_user_sessions, revoke_session,
    update_session_csrf,
};
pub use users::{find_user_by_email, find_user_by_id, insert_user, update_user};
