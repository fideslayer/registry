-- Persist explicit immutable snapshots of current Registry entities.
CREATE TABLE entity_versions (
    id UUID PRIMARY KEY,
    entity_type TEXT NOT NULL CHECK (entity_type IN ('flow', 'report')),
    entity_id TEXT NOT NULL,
    version INTEGER NOT NULL CHECK (version > 0),
    data TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE (entity_type, entity_id, version)
);

CREATE INDEX entity_versions_entity_created_at_idx
    ON entity_versions (entity_type, entity_id, created_at DESC);
