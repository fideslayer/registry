-- Bind persisted Systems to the workspace Auth Service validates for authorization.
ALTER TABLE systems ADD COLUMN workspace_id TEXT NOT NULL DEFAULT 'legacy-unassigned';
