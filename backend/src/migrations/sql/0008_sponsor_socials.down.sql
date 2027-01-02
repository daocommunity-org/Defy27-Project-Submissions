ALTER TABLE sponsors
    DROP CONSTRAINT IF EXISTS sponsors_x_url_check,
    DROP CONSTRAINT IF EXISTS sponsors_linkedin_url_check,
    DROP CONSTRAINT IF EXISTS sponsors_instagram_url_check,
    DROP CONSTRAINT IF EXISTS sponsors_github_url_check,
    DROP CONSTRAINT IF EXISTS sponsors_discord_url_check,
    DROP CONSTRAINT IF EXISTS sponsors_telegram_url_check,
    DROP COLUMN IF EXISTS x_url,
    DROP COLUMN IF EXISTS linkedin_url,
    DROP COLUMN IF EXISTS instagram_url,
    DROP COLUMN IF EXISTS github_url,
    DROP COLUMN IF EXISTS discord_url,
    DROP COLUMN IF EXISTS telegram_url;
