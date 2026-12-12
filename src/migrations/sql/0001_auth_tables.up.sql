DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_type WHERE typname = 'platform_role') THEN
        CREATE TYPE platform_role AS ENUM ('PARTICIPANT', 'SPONSOR', 'OC', 'ADMIN');
    END IF;
END
$$;

CREATE TABLE users (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    email text NOT NULL,
    display_name text NOT NULL CHECK (char_length(display_name) BETWEEN 1 AND 100),
    avatar_url text NULL,
    github_url text NULL,
    linkedin_url text NULL,
    disabled_at timestamptz NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX idx_users_email_lower ON users (lower(email));

CREATE TABLE identities (
    issuer text NOT NULL,
    subject text NOT NULL,
    user_id uuid NOT NULL REFERENCES users(id),
    PRIMARY KEY (issuer, subject)
);

CREATE TABLE event_settings (
    singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    name text NOT NULL,
    timezone text NOT NULL DEFAULT 'Asia/Kolkata',
    rules_version text NOT NULL,
    rules_markdown text NOT NULL,
    start_at timestamptz NOT NULL,
    end_at timestamptz NOT NULL,
    showcase_release_at timestamptz NULL,
    min_team_size integer NOT NULL DEFAULT 1 CHECK (min_team_size > 0),
    max_team_size integer NOT NULL CHECK (max_team_size >= min_team_size),
    CHECK (start_at < end_at)
);

CREATE TABLE admin_login_allowlist (
    singleton boolean PRIMARY KEY DEFAULT true CHECK (singleton),
    email text NOT NULL,
    user_id uuid NULL UNIQUE REFERENCES users(id),
    created_at timestamptz NOT NULL DEFAULT now(),
    revoked_at timestamptz NULL
);
CREATE UNIQUE INDEX idx_admin_allowlist_email_lower ON admin_login_allowlist (lower(email));

CREATE TABLE allowlist (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    email text NOT NULL,
    role platform_role NOT NULL CHECK (role <> 'ADMIN'),
    user_id uuid NULL UNIQUE REFERENCES users(id),
    appointed_by uuid NOT NULL REFERENCES users(id),
    created_at timestamptz NOT NULL DEFAULT now(),
    revoked_at timestamptz NULL
);
CREATE UNIQUE INDEX idx_allowlist_email_lower ON allowlist (lower(email));
CREATE INDEX idx_allowlist_active_role ON allowlist (role) WHERE revoked_at IS NULL;

CREATE TABLE oauth_login_attempts (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    state_hash bytea NOT NULL UNIQUE,
    browser_binding_hash bytea NOT NULL,
    nonce_hash bytea NOT NULL,
    pkce_ciphertext bytea NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL,
    consumed_at timestamptz NULL,
    CHECK (expires_at > created_at)
);
CREATE INDEX idx_oauth_login_attempts_expires_at ON oauth_login_attempts (expires_at);

CREATE TABLE sessions (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id uuid NOT NULL REFERENCES users(id),
    token_hash bytea NOT NULL UNIQUE,
    csrf_hash bytea NOT NULL,
    allowlist_id uuid NULL REFERENCES allowlist(id),
    admin_access boolean NULL REFERENCES admin_login_allowlist(singleton),
    created_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL,
    revoked_at timestamptz NULL,
    CHECK (num_nonnulls(allowlist_id, admin_access) = 1)
);
CREATE INDEX idx_sessions_user_id ON sessions (user_id);
CREATE INDEX idx_sessions_expires_at ON sessions (expires_at);
CREATE INDEX idx_sessions_active_allowlist ON sessions (allowlist_id) WHERE revoked_at IS NULL;
