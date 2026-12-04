-- Retain deleted run execution records while hiding them from product APIs.
ALTER TABLE runs ADD COLUMN IF NOT EXISTS deleted_at TEXT;
CREATE INDEX IF NOT EXISTS runs_active_created_at_idx ON runs (created_at DESC) WHERE deleted_at IS NULL;
