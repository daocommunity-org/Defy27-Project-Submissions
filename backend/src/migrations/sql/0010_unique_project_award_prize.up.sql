-- Enforce at most one winning project per prize tier (no duplicate prize awards across teams).
ALTER TABLE project_awards
    ADD CONSTRAINT uq_project_awards_prize_id UNIQUE (prize_id);
