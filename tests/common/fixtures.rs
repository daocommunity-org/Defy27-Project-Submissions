//! Database fixtures with explicit teardown for full-router HTTP tests.

use chrono::{Duration, Utc};
use project_submission::models::enums::PlatformRole;
use project_submission::models::{allowlist, sessions, users};
use project_submission::repositories::auth as auth_repo;
use project_submission::utils::auth::crypto::{random_token, sha256_bytes};
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set};
use uuid::Uuid;

/// Isolated user, allowlist entry, and active session created for a single HTTP test.
pub struct TestUserSession {
    /// Created user record.
    pub user: users::Model,
    /// Created allowlist record.
    pub allowlist: allowlist::Model,
    /// Primary active session record.
    pub session: sessions::Model,
    /// Plaintext cookie token for the primary session.
    pub session_token: String,
    /// Plaintext CSRF token for the primary session.
    pub csrf_token: String,
}

impl TestUserSession {
    /// Inserts a unique user, active allowlist entry, and 24h session.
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
                updated_at: Set(now),
            },
        )
        .await
        .expect("failed to insert test user");

        let entry = allowlist::ActiveModel {
            id: Set(Uuid::new_v4()),
            email: Set(email),
            role: Set(role),
            user_id: Set(Some(user.id)),
            appointed_by: Set(user.id),
            created_at: Set(now),
            revoked_at: Set(None),
        };
        let allowlist = sea_orm::ActiveModelTrait::insert(entry, db)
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

    /// Deletes all sessions, the allowlist entry, and the user in reverse FK order.
    pub async fn cleanup(self, db: &DatabaseConnection) {
        sessions::Entity::delete_many()
            .filter(sessions::Column::UserId.eq(self.user.id))
            .exec(db)
            .await
            .expect("failed to delete test sessions");

        allowlist::Entity::delete_by_id(self.allowlist.id)
            .exec(db)
            .await
            .expect("failed to delete test allowlist entry");

        users::Entity::delete_by_id(self.user.id)
            .exec(db)
            .await
            .expect("failed to delete test user");
    }
}
