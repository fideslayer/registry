-- Shared default environments apply to Systems that define no environments of their own.
-- No legacy data is migrated into this table.
CREATE TABLE IF NOT EXISTS shared_environments (
    environment_key TEXT PRIMARY KEY,
    initial_prompt TEXT NOT NULL,
    created_at TEXT NOT NULL
);
