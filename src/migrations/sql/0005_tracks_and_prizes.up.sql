-- Creates track_kind enum, tracks, and track_prizes tables for MAIN and SPONSOR tracks.

CREATE TYPE track_kind AS ENUM ('MAIN', 'SPONSOR');

CREATE TABLE tracks (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name text NOT NULL CHECK (char_length(trim(name)) BETWEEN 1 AND 120),
    kind track_kind NOT NULL,
    sponsor_id uuid NULL REFERENCES sponsors(id),
    description text NULL CHECK (description IS NULL OR char_length(description) <= 2000),
    display_order integer NOT NULL DEFAULT 0 CHECK (display_order BETWEEN 0 AND 10000),
    created_at timestamptz NOT NULL DEFAULT now(),
    created_by uuid NOT NULL REFERENCES users(id),
    updated_at timestamptz NOT NULL DEFAULT now(),
    updated_by uuid NULL REFERENCES users(id),
    CONSTRAINT chk_tracks_kind_sponsor CHECK (
        (kind = 'MAIN' AND sponsor_id IS NULL)
        OR (kind = 'SPONSOR' AND sponsor_id IS NOT NULL)
    )
);
CREATE UNIQUE INDEX idx_tracks_name_lower ON tracks (lower(trim(name)));
CREATE INDEX idx_tracks_kind ON tracks (kind);
CREATE INDEX idx_tracks_sponsor_id ON tracks (sponsor_id);
CREATE INDEX idx_tracks_order ON tracks (display_order, created_at, id);

CREATE TABLE track_prizes (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    track_id uuid NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    prize_name text NOT NULL CHECK (char_length(trim(prize_name)) BETWEEN 1 AND 120),
    prize text NOT NULL CHECK (char_length(trim(prize)) BETWEEN 1 AND 200),
    description text NULL CHECK (description IS NULL OR char_length(description) <= 1000),
    display_order integer NOT NULL DEFAULT 0 CHECK (display_order BETWEEN 0 AND 10000),
    created_at timestamptz NOT NULL DEFAULT now(),
    created_by uuid NOT NULL REFERENCES users(id),
    updated_at timestamptz NOT NULL DEFAULT now(),
    updated_by uuid NULL REFERENCES users(id)
);
CREATE UNIQUE INDEX idx_track_prizes_track_name_lower ON track_prizes (track_id, lower(trim(prize_name)));
CREATE INDEX idx_track_prizes_track_order ON track_prizes (track_id, display_order, created_at, id);
