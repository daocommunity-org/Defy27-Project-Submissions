-- Manual one-click switches gating submissions and public showcase independently of display timers.
ALTER TABLE event_settings
    ADD COLUMN submissions_open boolean NOT NULL DEFAULT true,
    ADD COLUMN showcase_open boolean NOT NULL DEFAULT false;

-- Backfill from current window state so existing deployments do not unexpectedly flip on upgrade.
UPDATE event_settings
SET submissions_open = (now() >= start_at AND now() < end_at),
    showcase_open = (now() >= showcase_release_at);
