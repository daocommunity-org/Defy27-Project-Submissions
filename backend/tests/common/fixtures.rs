//! Database fixtures with explicit teardown for full-router HTTP tests.

use chrono::{Duration, Utc};
use project_submission::models::enums::PlatformRole;
use project_submission::models::{
    admin_login_allowlist, allowlist, audit_logs, sessions, sponsors, users,
};
use project_submission::repositories::auth as auth_repo;
use project_submission::repositories::sponsors as sponsors_repo;
use project_submission::utils::auth::crypto::{random_token, sha256_bytes};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectOptions, ConnectionTrait, Database, DatabaseConnection,
    EntityTrait, QueryFilter, Set,
};
use uuid::Uuid;

const ADMIN_LOCK_KEY: i64 = 727_001;

/// Isolated user, allowlist entry, optional sponsor org, and active session for a single HTTP test.
pub struct TestUserSession {
    /// Created user record.
    pub user: users::Model,
    /// Created allowlist record.
    pub allowlist: allowlist::Model,
    /// Created sponsor organization when `role == PlatformRole::Sponsor`.
    pub sponsor: Option<sponsors::Model>,
    /// Primary active session record.
    pub session: sessions::Model,
    /// Plaintext cookie token for the primary session.
    pub session_token: String,
    /// Plaintext CSRF token for the primary session.
    pub csrf_token: String,
}

impl TestUserSession {
    /// Inserts a unique user, active allowlist entry (creating a sponsor org if `SPONSOR`), and 24h session.
    pub async fn create(db: &DatabaseConnection, role: PlatformRole) -> Self {
        let now = Utc::now().fixed_offset();
        let user_id = Uuid::new_v4();
        let email = format!("test-{user_id}@example.com");

        let user = auth_repo::insert_user(
            db,
            users::ActiveModel {
                id: Set(user_id),
                email: Set(email.clone()),
                display_name: Set("Test Builder".to_string()),
                avatar_url: Set(Some("https://example.com/pfp.png".to_string())),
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
        .expect("failed to insert test user");

        let sponsor = if role == PlatformRole::Sponsor {
            Some(
                sponsors_repo::insert_sponsor(
                    db,
                    sponsors::ActiveModel {
                        id: Set(Uuid::new_v4()),
                        name: Set(format!("Test Sponsor {user_id}")),
                        logo_url: Set(None),
                        description: Set(Some("Sponsor org created for integration test".into())),
                        website_url: Set(Some("https://sponsor.example.com".into())),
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
                .expect("failed to insert test sponsor org"),
            )
        } else {
            None
        };

        let entry = allowlist::ActiveModel {
            id: Set(Uuid::new_v4()),
            email: Set(email),
            role: Set(role),
            sponsor_id: Set(sponsor.as_ref().map(|s| s.id)),
            user_id: Set(Some(user.id)),
            created_at: Set(now),
            created_by: Set(user.id),
            updated_at: Set(now),
            updated_by: Set(None),
            revoked_at: Set(None),
        };
        let allowlist = entry
            .insert(db)
            .await
            .expect("failed to insert test allowlist entry");

        let session_token = random_token(32);
        let csrf_token = random_token(32);
        let session = auth_repo::insert_session(
            db,
            sessions::ActiveModel {
                id: Set(Uuid::new_v4()),
                user_id: Set(user.id),
                token_hash: Set(sha256_bytes(&session_token)),
                csrf_hash: Set(sha256_bytes(&csrf_token)),
                allowlist_id: Set(Some(allowlist.id)),
                admin_access: Set(None),
                created_at: Set(now),
                expires_at: Set(now + Duration::hours(24)),
                revoked_at: Set(None),
            },
        )
        .await
        .expect("failed to insert test session");

        Self {
            user,
            allowlist,
            sponsor,
            session,
            session_token,
            csrf_token,
        }
    }

    /// Inserts an additional active session for this user and returns `(raw_session_token, raw_csrf_token)`.
    pub async fn add_session(&self, db: &DatabaseConnection) -> (String, String) {
        let now = Utc::now().fixed_offset();
        let session_token = random_token(32);
        let csrf_token = random_token(32);

        auth_repo::insert_session(
            db,
            sessions::ActiveModel {
                id: Set(Uuid::new_v4()),
                user_id: Set(self.user.id),
                token_hash: Set(sha256_bytes(&session_token)),
                csrf_hash: Set(sha256_bytes(&csrf_token)),
                allowlist_id: Set(Some(self.allowlist.id)),
                admin_access: Set(None),
                created_at: Set(now),
                expires_at: Set(now + Duration::hours(24)),
                revoked_at: Set(None),
            },
        )
        .await
        .expect("failed to insert extra test session");

        (session_token, csrf_token)
    }

    /// Deletes audit logs, sessions, allowlist entry, optional sponsor org, and user in reverse FK order.
    pub async fn cleanup(self, db: &DatabaseConnection) {
        audit_logs::Entity::delete_many()
            .filter(audit_logs::Column::ActorId.eq(self.user.id))
            .exec(db)
            .await
            .expect("failed to delete test audit logs");

        sessions::Entity::delete_many()
            .filter(sessions::Column::UserId.eq(self.user.id))
            .exec(db)
            .await
            .expect("failed to delete test sessions");

        allowlist::Entity::delete_by_id(self.allowlist.id)
            .exec(db)
            .await
            .expect("failed to delete test allowlist entry");

        if let Some(sponsor) = self.sponsor {
            sponsors::Entity::delete_by_id(sponsor.id)
                .exec(db)
                .await
                .expect("failed to delete test sponsor org");
        }

        users::Entity::delete_by_id(self.user.id)
            .exec(db)
            .await
            .expect("failed to delete test user");
    }
}

/// Serialized singleton root `ADMIN` fixture guarded by a PostgreSQL advisory lock.
///
/// Saves and restores any pre-existing `admin_login_allowlist` row on [`Self::cleanup`].
pub struct TestAdminSession {
    lock_conn: DatabaseConnection,
    previous_admin: Option<admin_login_allowlist::Model>,
    /// Admin user record.
    pub user: users::Model,
    /// Active admin session record.
    pub session: sessions::Model,
    /// Plaintext session cookie token.
    pub session_token: String,
    /// Plaintext CSRF token.
    pub csrf_token: String,
}

impl TestAdminSession {
    /// Acquires the cross-process advisory lock, configures the singleton admin row, and creates a session.
    pub async fn create(db: &DatabaseConnection, database_url: &str) -> Self {
        let mut opts = ConnectOptions::new(database_url.to_string());
        opts.max_connections(1).min_connections(1);
        let lock_conn = Database::connect(opts)
            .await
            .expect("failed to open advisory lock connection");
        lock_conn
            .execute_unprepared(&format!("SELECT pg_advisory_lock({ADMIN_LOCK_KEY})"))
            .await
            .expect("failed to acquire admin advisory lock");

        let now = Utc::now().fixed_offset();
        let user_id = Uuid::new_v4();
        let email = format!("admin-{user_id}@example.com");

        let user = auth_repo::insert_user(
            db,
            users::ActiveModel {
                id: Set(user_id),
                email: Set(email.clone()),
                display_name: Set("Test Root Admin".to_string()),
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
        .expect("failed to insert test admin user");

        let previous_admin = admin_login_allowlist::Entity::find_by_id(true)
            .one(db)
            .await
            .expect("failed to inspect existing admin row");

        if let Some(ref existing) = previous_admin {
            let mut active: admin_login_allowlist::ActiveModel = existing.clone().into();
            active.email = Set(email);
            active.user_id = Set(Some(user.id));
            active.revoked_at = Set(None);
            active.updated_at = Set(now);
            active.updated_by = Set(Some(user.id));
            active
                .update(db)
                .await
                .expect("failed to replace admin allowlist for test");
        } else {
            admin_login_allowlist::ActiveModel {
                singleton: Set(true),
                email: Set(email),
                user_id: Set(Some(user.id)),
                created_at: Set(now),
                created_by: Set(None),
                updated_at: Set(now),
                updated_by: Set(Some(user.id)),
                revoked_at: Set(None),
            }
            .insert(db)
            .await
            .expect("failed to insert test admin allowlist row");
        }

        let session_token = random_token(32);
        let csrf_token = random_token(32);
        let session = auth_repo::insert_session(
            db,
            sessions::ActiveModel {
                id: Set(Uuid::new_v4()),
                user_id: Set(user.id),
                token_hash: Set(sha256_bytes(&session_token)),
                csrf_hash: Set(sha256_bytes(&csrf_token)),
                allowlist_id: Set(None),
                admin_access: Set(Some(true)),
                created_at: Set(now),
                expires_at: Set(now + Duration::hours(24)),
                revoked_at: Set(None),
            },
        )
        .await
        .expect("failed to insert test admin session");

        Self {
            lock_conn,
            previous_admin,
            user,
            session,
            session_token,
            csrf_token,
        }
    }

    /// Cleans up admin sessions, restores/removes `admin_login_allowlist`, deletes user, and releases the lock.
    pub async fn cleanup(self, db: &DatabaseConnection) {
        audit_logs::Entity::delete_many()
            .filter(audit_logs::Column::ActorId.eq(self.user.id))
            .exec(db)
            .await
            .expect("failed to delete admin audit logs");

        sessions::Entity::delete_many()
            .filter(sessions::Column::UserId.eq(self.user.id))
            .exec(db)
            .await
            .expect("failed to delete test admin sessions");

        if let Some(prev) = self.previous_admin {
            let mut active: admin_login_allowlist::ActiveModel =
                admin_login_allowlist::Entity::find_by_id(true)
                    .one(db)
                    .await
                    .expect("failed to query admin allowlist")
                    .expect("missing admin allowlist row")
                    .into();
            active.email = Set(prev.email);
            active.user_id = Set(prev.user_id);
            active.created_at = Set(prev.created_at);
            active.created_by = Set(prev.created_by);
            active.updated_at = Set(prev.updated_at);
            active.updated_by = Set(prev.updated_by);
            active.revoked_at = Set(prev.revoked_at);
            active
                .update(db)
                .await
                .expect("failed to restore previous admin row");
        } else {
            admin_login_allowlist::Entity::delete_by_id(true)
                .exec(db)
                .await
                .expect("failed to delete temporary admin allowlist row");
        }

        users::Entity::delete_by_id(self.user.id)
            .exec(db)
            .await
            .expect("failed to delete test admin user");

        let _ = self
            .lock_conn
            .execute_unprepared(&format!("SELECT pg_advisory_unlock({ADMIN_LOCK_KEY})"))
            .await;
    }
}
