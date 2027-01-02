ALTER TABLE tracks
    DROP CONSTRAINT IF EXISTS tracks_qualification_requirements_check,
    DROP CONSTRAINT IF EXISTS tracks_extra_points_check,
    DROP CONSTRAINT IF EXISTS tracks_resources_check,
    DROP COLUMN IF EXISTS qualification_requirements,
    DROP COLUMN IF EXISTS extra_points,
    DROP COLUMN IF EXISTS resources,
    DROP CONSTRAINT IF EXISTS tracks_description_check,
    ADD CONSTRAINT tracks_description_check CHECK (
        description IS NULL OR char_length(description) <= 2000
    );
