ALTER TABLE event_settings
    DROP COLUMN IF EXISTS showcase_open,
    DROP COLUMN IF EXISTS submissions_open;
