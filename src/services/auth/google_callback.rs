//! Service logic for completing the Google OAuth callback and allowlist gate.

use chrono::{Duration, Utc};
use sea_orm::{DbErr, Set, TransactionTrait};
use uuid::Uuid;

use crate::models::enums::PlatformRole;
use crate::models::{identities, oauth_login_attempts, sessions, users};
use crate::repositories::auth as auth_repo;
use crate::state::AppState;
use crate::utils::auth::crypto::{decrypt_pkce, random_token, sha256_bytes};
use crate::utils::auth::google::exchange_and_verify_google_code;

/// Outcome of completing the Google OAuth callback.
pub enum GoogleCallbackOutcome {
    /// Login succeeded and a session token was issued.
    Authorized {
        /// Resolved platform role.
        role: PlatformRole,
        /// Raw opaque session token to set in the session cookie.
        session_token: String,
    },
    /// Login was denied or failed; redirect to frontend login error code.
    Denied(&'static str),
}

/// Completes the Google OAuth callback, enforces the allowlist, binds user/identity, and issues a session.
pub async fn complete_google_callback(
    state: &AppState,
    code: &str,
    oauth_state: &str,
    browser_binding: &str,
) -> GoogleCallbackOutcome {
    let state_hash = sha256_bytes(oauth_state);
    let binding_hash = sha256_bytes(browser_binding);
    let now = Utc::now().fixed_offset();

    let attempt = match state
        .db
        .transaction::<_, Option<oauth_login_attempts::Model>, DbErr>(|txn| {
            Box::pin(async move {
                auth_repo::consume_oauth_attempt(txn, state_hash, binding_hash, now).await
            })
        })
        .await
    {
        Ok(Some(a)) => a,
        _ => return GoogleCallbackOutcome::Denied("LOGIN_FAILED"),
    };

    let Ok(pkce_verifier) = decrypt_pkce(&state.config.oauth_pkce_key, &attempt.pkce_ciphertext)
    else {
        return GoogleCallbackOutcome::Denied("LOGIN_FAILED");
    };

    let Ok(claims) =
        exchange_and_verify_google_code(state, code, &pkce_verifier, &attempt.nonce_hash).await
    else {
        return GoogleCallbackOutcome::Denied("LOGIN_FAILED");
    };

    let outcome = state
        .db
        .transaction::<_, GoogleCallbackOutcome, DbErr>(|txn| {
            Box::pin(async move {
                let email = claims.email.clone();

                let admin_entry = auth_repo::find_active_admin_allowlist(txn, &email).await?;
                let event_entry = auth_repo::find_active_allowlist(txn, &email).await?;

                // Reject ambiguous dual-role configuration (spec/01 §3.1: admin cannot hold an active event role).
                if admin_entry.is_some() && event_entry.is_some() {
                    return Ok(GoogleCallbackOutcome::Denied("LOGIN_FAILED"));
                }

                if admin_entry.is_none() && event_entry.is_none() {
                    return Ok(GoogleCallbackOutcome::Denied("ACCESS_DENIED"));
                }

                let existing_identity =
                    auth_repo::find_identity(txn, &claims.issuer, &claims.subject).await?;

                let user = if let Some(identity) = existing_identity {
                    let Some(mut user) = auth_repo::find_user_by_id(txn, identity.user_id).await?
                    else {
                        return Ok(GoogleCallbackOutcome::Denied("LOGIN_FAILED"));
                    };

                    if user.disabled_at.is_some() || user.email.to_lowercase() != email {
                        return Ok(GoogleCallbackOutcome::Denied("LOGIN_FAILED"));
                    }

                    if let Some(ref pic) = claims.picture
                        && user.avatar_url.as_deref() != Some(pic.as_str())
                    {
                        let mut active_user: users::ActiveModel = user.clone().into();
                        active_user.avatar_url = Set(Some(pic.clone()));
                        active_user.updated_at = Set(now);
                        active_user.updated_by = Set(Some(user.id));
                        user = auth_repo::update_user(txn, active_user).await?;
                    }
                    user
                } else {
                    if auth_repo::find_user_by_email(txn, &email).await?.is_some() {
                        return Ok(GoogleCallbackOutcome::Denied("LOGIN_FAILED"));
                    }

                    let fallback_name = email.split('@').next().unwrap_or("User");
                    let raw_name = claims
                        .name
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .unwrap_or(fallback_name);
                    let display_name: String = raw_name.chars().take(100).collect();

                    let new_user = auth_repo::insert_user(
                        txn,
                        users::ActiveModel {
                            id: Set(Uuid::new_v4()),
                            email: Set(email),
                            display_name: Set(display_name),
                            avatar_url: Set(claims.picture),
                            github_url: Set(None),
                            linkedin_url: Set(None),
                            disabled_at: Set(None),
                            created_at: Set(now),
                            created_by: Set(None),
                            updated_at: Set(now),
                            updated_by: Set(None),
                        },
                    )
                    .await?;

                    auth_repo::insert_identity(
                        txn,
                        identities::ActiveModel {
                            issuer: Set(claims.issuer),
                            subject: Set(claims.subject),
                            user_id: Set(new_user.id),
                        },
                    )
                    .await?;

                    new_user
                };

                let (role, allowlist_id, admin_access) = if let Some(admin) = admin_entry {
                    if auth_repo::find_active_allowlist_by_user_id(txn, user.id)
                        .await?
                        .is_some()
                    {
                        return Ok(GoogleCallbackOutcome::Denied("LOGIN_FAILED"));
                    }
                    match admin.user_id {
                        Some(bound_id) if bound_id != user.id => {
                            return Ok(GoogleCallbackOutcome::Denied("LOGIN_FAILED"));
                        }
                        None => {
                            auth_repo::bind_admin_user(txn, admin, user.id, now).await?;
                        }
                        Some(_) => {}
                    }
                    (PlatformRole::Admin, None, Some(true))
                } else if let Some(entry) = event_entry {
                    if auth_repo::find_active_admin_by_user_id(txn, user.id)
                        .await?
                        .is_some()
                    {
                        return Ok(GoogleCallbackOutcome::Denied("LOGIN_FAILED"));
                    }
                    let entry_id = entry.id;
                    let entry_role = entry.role;
                    match entry.user_id {
                        Some(bound_id) if bound_id != user.id => {
                            return Ok(GoogleCallbackOutcome::Denied("LOGIN_FAILED"));
                        }
                        None => {
                            auth_repo::bind_allowlist_user(txn, entry, user.id, now).await?;
                        }
                        Some(_) => {}
                    }
                    (entry_role, Some(entry_id), None)
                } else {
                    return Ok(GoogleCallbackOutcome::Denied("ACCESS_DENIED"));
                };

                let session_token = random_token(32);
                let csrf_token = random_token(32);

                auth_repo::insert_session(
                    txn,
                    sessions::ActiveModel {
                        id: Set(Uuid::new_v4()),
                        user_id: Set(user.id),
                        token_hash: Set(sha256_bytes(&session_token)),
                        csrf_hash: Set(sha256_bytes(&csrf_token)),
                        allowlist_id: Set(allowlist_id),
                        admin_access: Set(admin_access),
                        created_at: Set(now),
                        expires_at: Set(now + Duration::hours(24)),
                        revoked_at: Set(None),
                    },
                )
                .await?;

                Ok(GoogleCallbackOutcome::Authorized {
                    role,
                    session_token,
                })
            })
        })
        .await;

    outcome.unwrap_or(GoogleCallbackOutcome::Denied("LOGIN_FAILED"))
}
