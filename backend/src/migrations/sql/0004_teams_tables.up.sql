-- Creates teams and team_members tables for hackathon team formation and membership.

CREATE TABLE teams (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    name text NOT NULL CHECK (char_length(trim(name)) BETWEEN 1 AND 80),
    join_code text NOT NULL CHECK (char_length(join_code) BETWEEN 8 AND 32),
    leader_id uuid NOT NULL REFERENCES users(id),
    created_at timestamptz NOT NULL DEFAULT now(),
    created_by uuid NOT NULL REFERENCES users(id),
    updated_at timestamptz NOT NULL DEFAULT now(),
    updated_by uuid NULL REFERENCES users(id)
);
CREATE UNIQUE INDEX idx_teams_name_lower ON teams (lower(trim(name)));
CREATE UNIQUE INDEX idx_teams_join_code ON teams (join_code);
CREATE INDEX idx_teams_leader_id ON teams (leader_id);

CREATE TABLE team_members (
    team_id uuid NOT NULL REFERENCES teams(id) ON DELETE CASCADE,
    user_id uuid NOT NULL REFERENCES users(id),
    joined_at timestamptz NOT NULL DEFAULT now(),
    created_at timestamptz NOT NULL DEFAULT now(),
    created_by uuid NOT NULL REFERENCES users(id),
    updated_at timestamptz NOT NULL DEFAULT now(),
    updated_by uuid NULL REFERENCES users(id),
    PRIMARY KEY (team_id, user_id),
    CONSTRAINT uq_team_members_user_id UNIQUE (user_id)
);
CREATE INDEX idx_team_members_team_id ON team_members (team_id);
