//! Database-backed integration tests for `src/repositories/auth/`.
//!
//! Every test runs inside a SeaORM transaction that is explicitly rolled back so
//! no test records persist in PostgreSQL.

mod common;

use chrono::{Duration, Utc};
use project_submission::models::enums::PlatformRole;
use project_submission::models::{
    admin_login_allowlist, allowlist, identities, oauth_login_attempts, sessions, sponsors, users,
};
use project_submission::repositories::auth as auth_repo;
use project_submission::repositories::sponsors as sponsors_repo;
use project_submission::utils::auth::crypto::sha256_bytes;
use sea_orm::{ActiveModelTrait, ConnectionTrait, EntityTrait, Set, TransactionTrait};
use uuid::Uuid;

async fn insert_temp_user<C: sea_orm::ConnectionTrait>(db: &C, email: &str) -> users::Model {
    let now = Utc::now().fixed_offset();
    auth_repo::insert_user(
        db,
        users::ActiveModel {
            id: Set(Uuid::new_v4()),
            email: Set(email.to_string()),
            display_name: Set("Repo Test User".to_string()),
            avatar_url: Set(None),
            github_url: Set(None),
            linkedin_url: Set(None),
            disabled_at: Set(None),
            created_at: Set(now),
            created_by: Set(None),
            updated_at: Set(now),
            updated_by: Set(None),
        },
    )
    .await
    .expect("failed to insert temp user")
}

#[tokio::test]
async fn oauth_attempts_consume_once_and_reject_replay_wrong_binding_and_expiry() {
    let (db, _) = common::setup_test_db().await;
    let txn = db.begin().await.unwrap();
    let now = Utc::now().fixed_offset();

    let state_hash = sha256_bytes(&format!("state-{}", Uuid::new_v4()));
    let binding_hash = sha256_bytes("browser-bind-1");
    let nonce_hash = sha256_bytes("nonce-1");

    let inserted = auth_repo::insert_oauth_attempt(
        &txn,
        oauth_login_attempts::ActiveModel {
            id: Set(Uuid::new_v4()),
            state_hash: Set(state_hash.clone()),
            browser_binding_hash: Set(binding_hash.clone()),
            nonce_hash: Set(nonce_hash),
            pkce_ciphertext: Set(vec![1, 2, 3, 4]),
            created_at: Set(now),
            expires_at: Set(now + Duration::minutes(10)),
            consumed_at: Set(None),
        },
    )
    .await
    .unwrap();

    // Wrong browser binding must not consume.
    let wrong_bind =
        auth_repo::consume_oauth_attempt(&txn, state_hash.clone(), sha256_bytes("other"), now)
            .await
            .unwrap();
    assert!(wrong_bind.is_none());

    // First valid consume succeeds and sets consumed_at.
    let first =
        auth_repo::consume_oauth_attempt(&txn, state_hash.clone(), binding_hash.clone(), now)
            .await
            .unwrap();
    let consumed = first.expect("expected attempt to be consumed");
    assert_eq!(consumed.id, inserted.id);
    assert!(consumed.consumed_at.is_some());

    // Second consume (replay) returns None.
    let replay = auth_repo::consume_oauth_attempt(&txn, state_hash, binding_hash, now)
        .await
        .unwrap();
    assert!(replay.is_none());

    // Expired attempt must not be consumed.
    let exp_state = sha256_bytes(&format!("expired-{}", Uuid::new_v4()));
    let exp_bind = sha256_bytes("exp-bind");
    auth_repo::insert_oauth_attempt(
        &txn,
        oauth_login_attempts::ActiveModel {
            id: Set(Uuid::new_v4()),
            state_hash: Set(exp_state.clone()),
            browser_binding_hash: Set(exp_bind.clone()),
            nonce_hash: Set(sha256_bytes("exp-nonce")),
            pkce_ciphertext: Set(vec![5, 6, 7, 8]),
            created_at: Set(now - Duration::minutes(20)),
            expires_at: Set(now - Duration::minutes(1)),
            consumed_at: Set(None),
        },
    )
    .await
    .unwrap();
    let expired = auth_repo::consume_oauth_attempt(&txn, exp_state, exp_bind, now)
        .await
        .unwrap();
    assert!(expired.is_none());

    txn.rollback().await.unwrap();
}

#[tokio::test]
async fn users_and_identities_crud_and_mixed_case_lookup() {
    let (db, _) = common::setup_test_db().await;
    let txn = db.begin().await.unwrap();

    let id_suffix = Uuid::new_v4();
    let stored_email = format!("Alice-{id_suffix}@Example.COM");
    let query_email = format!("  aLiCe-{id_suffix}@eXaMpLe.CoM  ");

    let user = insert_temp_user(&txn, &stored_email).await;

    let by_id = auth_repo::find_user_by_id(&txn, user.id).await.unwrap();
    assert_eq!(by_id.unwrap().id, user.id);

    // Mixed-case, padded query must match.
    let by_email = auth_repo::find_user_by_email(&txn, &query_email)
        .await
        .unwrap();
    assert_eq!(by_email.unwrap().id, user.id);

    let mut active: users::ActiveModel = user.clone().into();
    active.display_name = Set("Alice Updated".to_string());
    let updated = auth_repo::update_user(&txn, active).await.unwrap();
    assert_eq!(updated.display_name, "Alice Updated");

    let subject = format!("google-sub-{id_suffix}");
    let inserted_id = auth_repo::insert_identity(
        &txn,
        identities::ActiveModel {
            issuer: Set("https://accounts.google.com".to_string()),
            subject: Set(subject.clone()),
            user_id: Set(user.id),
        },
    )
    .await
    .unwrap();
    assert_eq!(inserted_id.user_id, user.id);

    let found_id = auth_repo::find_identity(&txn, "https://accounts.google.com", &subject)
        .await
        .unwrap();
    assert_eq!(found_id.unwrap().user_id, user.id);

    let missing_id = auth_repo::find_identity(&txn, "https://accounts.google.com", "nonexistent")
        .await
        .unwrap();
    assert!(missing_id.is_none());

    txn.rollback().await.unwrap();
}

#[tokio::test]
async fn allowlist_and_admin_allowlist_mixed_case_guards_and_user_lookups() {
    let (db, _) = common::setup_test_db().await;
    let txn = db.begin().await.unwrap();
    txn.execute_unprepared("SELECT pg_advisory_xact_lock(727001)")
        .await
        .unwrap();
    let now = Utc::now().fixed_offset();

    let user = insert_temp_user(&txn, &format!("allow-{}@example.com", Uuid::new_v4())).await;
    let active_email = format!("Participant-{}@Example.com", Uuid::new_v4());
    let revoked_email = format!("Revoked-{}@Example.com", Uuid::new_v4());

    // DB constraint rejects SPONSOR without sponsor_id.
    assert!(
        allowlist::ActiveModel {
            id: Set(Uuid::new_v4()),
            email: Set(format!("bad-sponsor-{}@example.com", Uuid::new_v4())),
            role: Set(PlatformRole::Sponsor),
            sponsor_id: Set(None),
            user_id: Set(None),
            created_at: Set(now),
            created_by: Set(user.id),
            updated_at: Set(now),
            updated_by: Set(None),
            revoked_at: Set(None),
        }
        .insert(&txn)
        .await
        .is_err()
    );
    txn.rollback().await.unwrap();

    let txn = db.begin().await.unwrap();
    txn.execute_unprepared("SELECT pg_advisory_xact_lock(727001)")
        .await
        .unwrap();
    let user = insert_temp_user(&txn, &format!("allow-{}@example.com", Uuid::new_v4())).await;
    let other_user = insert_temp_user(&txn, &format!("other-{}@example.com", Uuid::new_v4())).await;
    let sponsor = sponsors_repo::insert_sponsor(
        &txn,
        sponsors::ActiveModel {
            id: Set(Uuid::new_v4()),
            name: Set(format!("Repo Sponsor {}", Uuid::new_v4())),
            logo_url: Set(None),
            description: Set(None),
            website_url: Set(None),
            x_url: Set(None),
            linkedin_url: Set(None),
            instagram_url: Set(None),
            github_url: Set(None),
            discord_url: Set(None),
            telegram_url: Set(None),
            created_at: Set(now),
            created_by: Set(user.id),
            updated_at: Set(now),
            updated_by: Set(None),
        },
    )
    .await
    .unwrap();

    let entry = allowlist::ActiveModel {
        id: Set(Uuid::new_v4()),
        email: Set(active_email.clone()),
        role: Set(PlatformRole::Participant),
        sponsor_id: Set(None),
        user_id: Set(None),
        created_at: Set(now),
        created_by: Set(user.id),
        updated_at: Set(now),
        updated_by: Set(None),
        revoked_at: Set(None),
    }
    .insert(&txn)
    .await
    .unwrap();

    let revoked_entry = allowlist::ActiveModel {
        id: Set(Uuid::new_v4()),
        email: Set(revoked_email.clone()),
        role: Set(PlatformRole::Sponsor),
        sponsor_id: Set(Some(sponsor.id)),
        user_id: Set(None),
        created_at: Set(now),
        created_by: Set(user.id),
        updated_at: Set(now),
        updated_by: Set(None),
        revoked_at: Set(Some(now)),
    }
    .insert(&txn)
    .await
    .unwrap();

    // Mixed-case lookup finds active entry and excludes revoked entry.
    let found =
        auth_repo::find_active_allowlist(&txn, &format!("  {}  ", active_email.to_uppercase()))
            .await
            .unwrap()
            .expect("expected active allowlist entry");
    assert_eq!(found.id, entry.id);
    assert!(
        auth_repo::find_active_allowlist(&txn, &revoked_email.to_uppercase())
            .await
            .unwrap()
            .is_none()
    );

    // Binding revoked entry must fail.
    assert!(
        auth_repo::bind_allowlist_user(&txn, revoked_entry, user.id, now)
            .await
            .is_err()
    );

    // Binding active unbound entry succeeds, and rebinding to another user fails.
    auth_repo::bind_allowlist_user(&txn, entry.clone(), user.id, now)
        .await
        .unwrap();
    assert!(
        auth_repo::bind_allowlist_user(&txn, entry.clone(), other_user.id, now)
            .await
            .is_err()
    );

    // Active lookups by id and user_id work.
    assert_eq!(
        auth_repo::find_active_allowlist_by_id(&txn, entry.id)
            .await
            .unwrap()
            .unwrap()
            .user_id,
        Some(user.id)
    );
    assert_eq!(
        auth_repo::find_active_allowlist_by_user_id(&txn, user.id)
            .await
            .unwrap()
            .unwrap()
            .id,
        entry.id
    );

    // Safely test singleton admin_login_allowlist inside the rolled-back transaction.
    let admin_email = format!("Admin-{}@Example.COM", Uuid::new_v4());
    let existing_admin = admin_login_allowlist::Entity::find_by_id(true)
        .one(&txn)
        .await
        .unwrap();
    let admin_row = if let Some(existing) = existing_admin {
        let mut active: admin_login_allowlist::ActiveModel = existing.into();
        active.email = Set(admin_email.clone());
        active.user_id = Set(None);
        active.revoked_at = Set(None);
        active.update(&txn).await.unwrap()
    } else {
        admin_login_allowlist::ActiveModel {
            singleton: Set(true),
            email: Set(admin_email.clone()),
            user_id: Set(None),
            created_at: Set(now),
            created_by: Set(None),
            updated_at: Set(now),
            updated_by: Set(None),
            revoked_at: Set(None),
        }
        .insert(&txn)
        .await
        .unwrap()
    };

    let found_admin =
        auth_repo::find_active_admin_allowlist(&txn, &format!(" {} ", admin_email.to_uppercase()))
            .await
            .unwrap()
            .expect("expected active admin allowlist entry");
    assert!(found_admin.singleton);

    auth_repo::bind_admin_user(&txn, admin_row.clone(), user.id, now)
        .await
        .unwrap();
    assert!(
        auth_repo::bind_admin_user(&txn, admin_row, other_user.id, now)
            .await
            .is_err()
    );

    // Both active admin and active allowlist lookups return Some -> dual-role detectable.
    assert!(
        auth_repo::find_active_admin_by_user_id(&txn, user.id)
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        auth_repo::find_active_allowlist_by_user_id(&txn, user.id)
            .await
            .unwrap()
            .is_some()
    );

    txn.rollback().await.unwrap();
}

#[tokio::test]
async fn sessions_lifecycle_csrf_rotation_and_scoped_revocation() {
    let (db, _) = common::setup_test_db().await;
    let txn = db.begin().await.unwrap();
    let now = Utc::now().fixed_offset();

    let user1 = insert_temp_user(&txn, &format!("s1-{}@example.com", Uuid::new_v4())).await;
    let user2 = insert_temp_user(&txn, &format!("s2-{}@example.com", Uuid::new_v4())).await;

    let entry1 = allowlist::ActiveModel {
        id: Set(Uuid::new_v4()),
        email: Set(user1.email.clone()),
        role: Set(PlatformRole::Participant),
        sponsor_id: Set(None),
        user_id: Set(Some(user1.id)),
        created_at: Set(now),
        created_by: Set(user1.id),
        updated_at: Set(now),
        updated_by: Set(None),
        revoked_at: Set(None),
    }
    .insert(&txn)
    .await
    .unwrap();

    let entry2 = allowlist::ActiveModel {
        id: Set(Uuid::new_v4()),
        email: Set(user2.email.clone()),
        role: Set(PlatformRole::Participant),
        sponsor_id: Set(None),
        user_id: Set(Some(user2.id)),
        created_at: Set(now),
        created_by: Set(user2.id),
        updated_at: Set(now),
        updated_by: Set(None),
        revoked_at: Set(None),
    }
    .insert(&txn)
    .await
    .unwrap();

    let tok1a = sha256_bytes(&format!("t1a-{}", Uuid::new_v4()));
    let tok1b = sha256_bytes(&format!("t1b-{}", Uuid::new_v4()));
    let tok_exp = sha256_bytes(&format!("texp-{}", Uuid::new_v4()));
    let tok2 = sha256_bytes(&format!("t2-{}", Uuid::new_v4()));

    let s1a = auth_repo::insert_session(
        &txn,
        sessions::ActiveModel {
            id: Set(Uuid::new_v4()),
            user_id: Set(user1.id),
            token_hash: Set(tok1a.clone()),
            csrf_hash: Set(sha256_bytes("csrf-old")),
            allowlist_id: Set(Some(entry1.id)),
            admin_access: Set(None),
            created_at: Set(now),
            expires_at: Set(now + Duration::hours(24)),
            revoked_at: Set(None),
        },
    )
    .await
    .unwrap();

    auth_repo::insert_session(
        &txn,
        sessions::ActiveModel {
            id: Set(Uuid::new_v4()),
            user_id: Set(user1.id),
            token_hash: Set(tok1b.clone()),
            csrf_hash: Set(sha256_bytes("csrf-1b")),
            allowlist_id: Set(Some(entry1.id)),
            admin_access: Set(None),
            created_at: Set(now),
            expires_at: Set(now + Duration::hours(24)),
            revoked_at: Set(None),
        },
    )
    .await
    .unwrap();

    auth_repo::insert_session(
        &txn,
        sessions::ActiveModel {
            id: Set(Uuid::new_v4()),
            user_id: Set(user1.id),
            token_hash: Set(tok_exp.clone()),
            csrf_hash: Set(sha256_bytes("csrf-exp")),
            allowlist_id: Set(Some(entry1.id)),
            admin_access: Set(None),
            created_at: Set(now - Duration::hours(25)),
            expires_at: Set(now - Duration::hours(1)),
            revoked_at: Set(None),
        },
    )
    .await
    .unwrap();

    auth_repo::insert_session(
        &txn,
        sessions::ActiveModel {
            id: Set(Uuid::new_v4()),
            user_id: Set(user2.id),
            token_hash: Set(tok2.clone()),
            csrf_hash: Set(sha256_bytes("csrf-2")),
            allowlist_id: Set(Some(entry2.id)),
            admin_access: Set(None),
            created_at: Set(now),
            expires_at: Set(now + Duration::hours(24)),
            revoked_at: Set(None),
        },
    )
    .await
    .unwrap();

    assert!(
        auth_repo::find_active_session_by_hash(&txn, tok1a.clone(), now)
            .await
            .unwrap()
            .is_some()
    );
    assert!(
        auth_repo::find_active_session_by_hash(&txn, tok_exp, now)
            .await
            .unwrap()
            .is_none()
    );

    let new_csrf_hash = sha256_bytes("csrf-new");
    let rotated = auth_repo::update_session_csrf(&txn, s1a, new_csrf_hash.clone())
        .await
        .unwrap();
    assert_eq!(rotated.csrf_hash, new_csrf_hash);

    auth_repo::revoke_session(&txn, rotated, now).await.unwrap();
    assert!(
        auth_repo::find_active_session_by_hash(&txn, tok1a, now)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        auth_repo::find_active_session_by_hash(&txn, tok1b.clone(), now)
            .await
            .unwrap()
            .is_some()
    );

    auth_repo::revoke_all_user_sessions(&txn, user1.id, now)
        .await
        .unwrap();
    assert!(
        auth_repo::find_active_session_by_hash(&txn, tok1b, now)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        auth_repo::find_active_session_by_hash(&txn, tok2, now)
            .await
            .unwrap()
            .is_some()
    );

    txn.rollback().await.unwrap();
}
