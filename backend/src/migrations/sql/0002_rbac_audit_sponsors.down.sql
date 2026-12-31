DROP TABLE IF EXISTS audit_logs;

DROP INDEX IF EXISTS idx_allowlist_sponsor_id;
ALTER TABLE allowlist DROP CONSTRAINT IF EXISTS chk_allowlist_sponsor_role;
ALTER TABLE allowlist DROP COLUMN IF EXISTS sponsor_id;

DROP TABLE IF EXISTS sponsors;

ALTER TABLE allowlist
    DROP COLUMN IF EXISTS updated_by,
    DROP COLUMN IF EXISTS updated_at;
ALTER TABLE allowlist
    RENAME COLUMN created_by TO appointed_by;

ALTER TABLE admin_login_allowlist
    DROP COLUMN IF EXISTS updated_by,
    DROP COLUMN IF EXISTS updated_at,
    DROP COLUMN IF EXISTS created_by;

ALTER TABLE event_settings
    DROP COLUMN IF EXISTS updated_by,
    DROP COLUMN IF EXISTS updated_at,
    DROP COLUMN IF EXISTS created_by,
    DROP COLUMN IF EXISTS created_at;

ALTER TABLE users
    DROP COLUMN IF EXISTS updated_by,
    DROP COLUMN IF EXISTS created_by;
