-- Reverts event_settings constraints added in 0003_event_settings_constraints.up.sql.

ALTER TABLE event_settings
    DROP CONSTRAINT IF EXISTS chk_event_settings_rules_markdown_len,
    DROP CONSTRAINT IF EXISTS chk_event_settings_rules_version_len,
    DROP CONSTRAINT IF EXISTS chk_event_settings_timezone_len,
    DROP CONSTRAINT IF EXISTS chk_event_settings_name_len,
    DROP CONSTRAINT IF EXISTS chk_event_settings_max_team_size_cap,
    DROP CONSTRAINT IF EXISTS chk_event_settings_showcase_after_end;

ALTER TABLE event_settings
    ALTER COLUMN max_team_size DROP DEFAULT,
    ALTER COLUMN min_team_size SET DEFAULT 1;

ALTER TABLE event_settings
    ALTER COLUMN showcase_release_at DROP NOT NULL;
