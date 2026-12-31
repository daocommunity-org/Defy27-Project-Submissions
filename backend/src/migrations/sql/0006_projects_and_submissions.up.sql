-- Creates project_status and deployment_network enums, projects, and project_sponsor_applications tables.

CREATE TYPE project_status AS ENUM ('DRAFT', 'SUBMITTED', 'DISQUALIFIED');
CREATE TYPE deployment_network AS ENUM ('MAINNET', 'TESTNET', 'LOCALNET');

CREATE TABLE projects (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    team_id uuid NOT NULL UNIQUE REFERENCES teams(id) ON DELETE CASCADE,
    slug text NOT NULL CHECK (char_length(slug) BETWEEN 1 AND 120),
    status project_status NOT NULL DEFAULT 'DRAFT',
    revision integer NOT NULL DEFAULT 0 CHECK (revision >= 0),

    -- Step 1: Basics & Story
    name text NULL CHECK (name IS NULL OR char_length(trim(name)) BETWEEN 1 AND 80),
    tagline text NULL CHECK (tagline IS NULL OR char_length(trim(tagline)) BETWEEN 1 AND 140),
    description text NULL CHECK (description IS NULL OR char_length(description) <= 20000),
    how_its_made text NULL CHECK (how_its_made IS NULL OR char_length(how_its_made) <= 20000),

    -- Step 2: Tracks & Links
    main_track_id uuid NULL REFERENCES tracks(id) ON DELETE SET NULL,
    source_code_url text NULL CHECK (source_code_url IS NULL OR char_length(source_code_url) <= 2048),
    live_demo_url text NULL CHECK (live_demo_url IS NULL OR char_length(live_demo_url) <= 2048),
    pitch_deck_url text NULL CHECK (pitch_deck_url IS NULL OR char_length(pitch_deck_url) <= 2048),

    -- Step 3: Media
    logo_url text NULL CHECK (logo_url IS NULL OR char_length(logo_url) <= 2048),
    cover_image_url text NULL CHECK (cover_image_url IS NULL OR char_length(cover_image_url) <= 2048),
    gallery_images jsonb NOT NULL DEFAULT '[]'::jsonb,
    demo_video_url text NULL CHECK (demo_video_url IS NULL OR char_length(demo_video_url) <= 2048),

    -- Step 4: Tech Stack & Blockchain Deployments
    tech_stack jsonb NOT NULL DEFAULT '{"languages":[],"frameworks":[],"web3Tech":[],"aiAndMl":[],"databasesAndInfra":[],"otherTools":[]}'::jsonb,
    chains jsonb NOT NULL DEFAULT '[]'::jsonb,
    deployments jsonb NOT NULL DEFAULT '[]'::jsonb,

    -- Lifecycle & Audit
    submitted_at timestamptz NULL,
    disqualified_at timestamptz NULL,
    disqualification_reason text NULL CHECK (disqualification_reason IS NULL OR char_length(disqualification_reason) <= 500),
    created_at timestamptz NOT NULL DEFAULT now(),
    created_by uuid NOT NULL REFERENCES users(id),
    updated_at timestamptz NOT NULL DEFAULT now(),
    updated_by uuid NULL REFERENCES users(id)
);
CREATE UNIQUE INDEX idx_projects_slug_lower ON projects (lower(slug));
CREATE INDEX idx_projects_status ON projects (status);
CREATE INDEX idx_projects_main_track_id ON projects (main_track_id);

CREATE TABLE project_sponsor_applications (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id uuid NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    track_id uuid NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    integration_explanation text NULL CHECK (integration_explanation IS NULL OR char_length(integration_explanation) <= 5000),
    code_reference_urls jsonb NOT NULL DEFAULT '[]'::jsonb,
    feedback_rating smallint NULL CHECK (feedback_rating IS NULL OR feedback_rating BETWEEN 1 AND 10),
    feedback_comment text NULL CHECK (feedback_comment IS NULL OR char_length(feedback_comment) <= 2000),
    created_at timestamptz NOT NULL DEFAULT now(),
    created_by uuid NOT NULL REFERENCES users(id),
    updated_at timestamptz NOT NULL DEFAULT now(),
    updated_by uuid NULL REFERENCES users(id),
    CONSTRAINT uq_project_sponsor_apps_project_track UNIQUE (project_id, track_id)
);
CREATE INDEX idx_project_sponsor_apps_project_id ON project_sponsor_applications (project_id);
CREATE INDEX idx_project_sponsor_apps_track_id ON project_sponsor_applications (track_id);
