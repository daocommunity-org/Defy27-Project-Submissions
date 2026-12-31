-- Creates project_awards join table linking projects to awarded track prizes.

CREATE TABLE project_awards (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id uuid NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    prize_id uuid NOT NULL REFERENCES track_prizes(id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    created_by uuid NOT NULL REFERENCES users(id),
    updated_at timestamptz NOT NULL DEFAULT now(),
    updated_by uuid NULL REFERENCES users(id),
    CONSTRAINT uq_project_awards_project_prize UNIQUE (project_id, prize_id)
);
CREATE INDEX idx_project_awards_project_id ON project_awards (project_id);
CREATE INDEX idx_project_awards_prize_id ON project_awards (prize_id);
