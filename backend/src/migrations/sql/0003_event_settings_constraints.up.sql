-- Tightens event_settings constraints: mandatory showcase_release_at >= end_at,
-- team-size defaults min=4 / max=6 (capped at 20), and string length checks.

UPDATE event_settings
SET showcase_release_at = end_at
WHERE showcase_release_at IS NULL;

ALTER TABLE event_settings
    ALTER COLUMN showcase_release_at SET NOT NULL;

ALTER TABLE event_settings
    ADD CONSTRAINT chk_event_settings_showcase_after_end
    CHECK (showcase_release_at >= end_at);

ALTER TABLE event_settings
    ALTER COLUMN min_team_size SET DEFAULT 4,
    ALTER COLUMN max_team_size SET DEFAULT 6;

ALTER TABLE event_settings
    ADD CONSTRAINT chk_event_settings_max_team_size_cap
    CHECK (max_team_size <= 20);

ALTER TABLE event_settings
    ADD CONSTRAINT chk_event_settings_name_len
    CHECK (char_length(trim(name)) BETWEEN 1 AND 120),
    ADD CONSTRAINT chk_event_settings_timezone_len
    CHECK (char_length(trim(timezone)) BETWEEN 1 AND 64),
    ADD CONSTRAINT chk_event_settings_rules_version_len
    CHECK (char_length(trim(rules_version)) BETWEEN 1 AND 40),
    ADD CONSTRAINT chk_event_settings_rules_markdown_len
    CHECK (char_length(rules_markdown) <= 50000);
