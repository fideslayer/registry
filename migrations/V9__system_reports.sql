-- Persist reusable System-owned agent-validation report templates.
CREATE TABLE IF NOT EXISTS reports (
    id TEXT PRIMARY KEY,
    system_id UUID NOT NULL REFERENCES systems(id),
    data TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
);

CREATE INDEX IF NOT EXISTS reports_active_system_created_at_idx
    ON reports (system_id, created_at DESC)
    WHERE deleted_at IS NULL;
