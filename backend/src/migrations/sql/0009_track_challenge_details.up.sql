-- Expand tracks.description cap for rich Markdown challenge briefs and add
-- structured qualification requirements, extra points, and resource links.
ALTER TABLE tracks
    DROP CONSTRAINT IF EXISTS tracks_description_check,
    ADD CONSTRAINT tracks_description_check CHECK (
        description IS NULL OR char_length(description) <= 10000
    ),
    ADD COLUMN qualification_requirements jsonb NOT NULL DEFAULT '[]'::jsonb,
    ADD COLUMN extra_points jsonb NOT NULL DEFAULT '[]'::jsonb,
    ADD COLUMN resources jsonb NOT NULL DEFAULT '[]'::jsonb,
    ADD CONSTRAINT tracks_qualification_requirements_check CHECK (
        jsonb_typeof(qualification_requirements) = 'array'
        AND jsonb_array_length(qualification_requirements) <= 20
    ),
    ADD CONSTRAINT tracks_extra_points_check CHECK (
        jsonb_typeof(extra_points) = 'array'
        AND jsonb_array_length(extra_points) <= 20
    ),
    ADD CONSTRAINT tracks_resources_check CHECK (
        jsonb_typeof(resources) = 'array'
        AND jsonb_array_length(resources) <= 20
    );
