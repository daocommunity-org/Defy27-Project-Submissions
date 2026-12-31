-- Adds standard audit columns (created_at/created_by/updated_at/updated_by),
-- simplified sponsor organizations, allowlist.sponsor_id linkage, and append-only audit_logs.

ALTER TABLE users
    ADD COLUMN created_by uuid NULL REFERENCES users(id),
    ADD COLUMN updated_by uuid NULL REFERENCES users(id);

ALTER TABLE event_settings
    ADD COLUMN created_at timestamptz NOT NULL DEFAULT now(),
    ADD COLUMN created_by uuid NULL REFERENCES users(id),
    ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now(),
    ADD COLUMN updated_by uuid NULL REFERENCES users(id);

ALTER TABLE admin_login_allowlist
    ADD COLUMN created_by uuid NULL REFERENCES users(id),
    ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now(),
    ADD COLUMN updated_by uuid NULL REFERENCES users(id);

ALTER TABLE allowlist
    RENAME COLUMN appointed_by TO created_by;

ALTER TABLE allowlist
    ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now(),
    ADD COLUMN updated_by uuid NULL REFERENCES users(id);

CREATE TABLE sponsors (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name text NOT NULL CHECK (char_length(trim(name)) BETWEEN 1 AND 120),
    logo_url text NULL,
    description text NULL CHECK (description IS NULL OR char_length(description) <= 2000),
    website_url text NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    created_by uuid NOT NULL REFERENCES users(id),
    updated_at timestamptz NOT NULL DEFAULT now(),
    updated_by uuid NULL REFERENCES users(id)
);
CREATE UNIQUE INDEX idx_sponsors_name_lower ON sponsors (lower(trim(name)));

ALTER TABLE allowlist
    ADD COLUMN sponsor_id uuid NULL REFERENCES sponsors(id);

ALTER TABLE allowlist
    ADD CONSTRAINT chk_allowlist_sponsor_role
    CHECK (
        (role = 'SPONSOR' AND sponsor_id IS NOT NULL)
        OR (role <> 'SPONSOR' AND sponsor_id IS NULL)
    );

CREATE INDEX idx_allowlist_sponsor_id ON allowlist (sponsor_id) WHERE sponsor_id IS NOT NULL;

CREATE TABLE audit_logs (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    actor_id uuid NULL REFERENCES users(id),
    action text NOT NULL,
    target_type text NOT NULL,
    target_id uuid NULL,
    reason text NULL,
    metadata jsonb NOT NULL DEFAULT '{}'::jsonb,
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX idx_audit_logs_created_at ON audit_logs (created_at DESC, id DESC);
CREATE INDEX idx_audit_logs_target ON audit_logs (target_type, target_id) WHERE target_id IS NOT NULL;
