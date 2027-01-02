-- Add optional HTTPS social/community URLs to sponsor organizations.
ALTER TABLE sponsors
    ADD COLUMN x_url text,
    ADD COLUMN linkedin_url text,
    ADD COLUMN instagram_url text,
    ADD COLUMN github_url text,
    ADD COLUMN discord_url text,
    ADD COLUMN telegram_url text,
    ADD CONSTRAINT sponsors_x_url_check CHECK (
        x_url IS NULL OR (char_length(x_url) <= 2048 AND x_url ~* '^https://[^[:space:][:cntrl:]]+$')
    ),
    ADD CONSTRAINT sponsors_linkedin_url_check CHECK (
        linkedin_url IS NULL OR (char_length(linkedin_url) <= 2048 AND linkedin_url ~* '^https://[^[:space:][:cntrl:]]+$')
    ),
    ADD CONSTRAINT sponsors_instagram_url_check CHECK (
        instagram_url IS NULL OR (char_length(instagram_url) <= 2048 AND instagram_url ~* '^https://[^[:space:][:cntrl:]]+$')
    ),
    ADD CONSTRAINT sponsors_github_url_check CHECK (
        github_url IS NULL OR (char_length(github_url) <= 2048 AND github_url ~* '^https://[^[:space:][:cntrl:]]+$')
    ),
    ADD CONSTRAINT sponsors_discord_url_check CHECK (
        discord_url IS NULL OR (char_length(discord_url) <= 2048 AND discord_url ~* '^https://[^[:space:][:cntrl:]]+$')
    ),
    ADD CONSTRAINT sponsors_telegram_url_check CHECK (
        telegram_url IS NULL OR (char_length(telegram_url) <= 2048 AND telegram_url ~* '^https://[^[:space:][:cntrl:]]+$')
    );
