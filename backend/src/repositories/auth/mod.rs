//! Auth, allowlist, identity, and session database repository modules.

pub mod allowlist;
pub mod identities;
pub mod oauth_attempts;
pub mod sessions;
pub mod users;

pub use allowlist::{
    AllowlistFilter, bind_admin_user, bind_allowlist_user, find_active_admin_allowlist,
    find_active_admin_allowlist_unlocked, find_active_admin_by_user_id, find_active_allowlist,
    find_active_allowlist_by_id, find_active_allowlist_by_user_id,
    find_active_allowlist_by_user_id_for_update, find_admin_singleton_for_update,
    find_allowlist_by_id, find_allowlist_by_id_for_update, find_any_allowlist_by_email,
    insert_admin_allowlist, insert_allowlist, list_allowlist, lock_admin_allowlist_boundary,
    update_admin_allowlist, update_allowlist,
};
pub use identities::{find_identity, insert_identity};
pub use oauth_attempts::{consume_oauth_attempt, insert_oauth_attempt};
pub use sessions::{
    find_active_session_by_hash, insert_session, revoke_all_admin_sessions,
    revoke_all_user_sessions, revoke_session, revoke_sessions_by_allowlist_id, update_session_csrf,
};
pub use users::{
    find_user_by_email, find_user_by_id, find_user_by_id_for_update, insert_user, update_user,
};
