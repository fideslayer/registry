-- Make System the authoritative identity for environments and membership.
-- Legacy environment settings were stored as JSON under settings.environment_settings.
CREATE TABLE IF NOT EXISTS environments (
    id TEXT PRIMARY KEY,
    system_id TEXT NOT NULL,
    name TEXT NOT NULL,
    initial_prompt TEXT NOT NULL,
    site_url TEXT,
    runtime TEXT NOT NULL DEFAULT 'kubernetes',
    access_policy TEXT,
    created_at TEXT NOT NULL,
    FOREIGN KEY(system_id) REFERENCES systems(id)
);

-- Backfill Systems and relational Environments from the legacy settings JSON. The
-- generated identifier matches the established System id normalization and uses
-- the legacy display name only during this one-time migration.
WITH legacy_environments AS (
    SELECT
        environment.key AS environment_id,
        COALESCE(
            NULLIF(BTRIM(environment.value ->> 'system_id'), ''),
            NULLIF(BTRIM(environment.value ->> 'system_name'), ''),
            environment.key
        ) AS legacy_system,
        environment.value AS data
    FROM settings
    CROSS JOIN LATERAL jsonb_each(settings.data::jsonb -> 'environments') AS environment(key, value)
    WHERE settings.key = 'environment_settings'
),
resolved_environments AS (
    SELECT
        environment_id,
        BTRIM(REGEXP_REPLACE(LOWER(legacy_system), '[^a-z0-9]+', '-', 'g'), '-') AS system_id,
        legacy_system AS system_name,
        data
    FROM legacy_environments
)
INSERT INTO systems (id, name, workspace_id, created_at)
SELECT DISTINCT ON (system_id)
    system_id,
    system_name,
    'legacy-unassigned',
    '1970-01-01T00:00:00Z'
FROM resolved_environments
WHERE system_id <> ''
ON CONFLICT (id) DO NOTHING;

WITH legacy_environments AS (
    SELECT
        environment.key AS environment_id,
        COALESCE(
            NULLIF(BTRIM(environment.value ->> 'system_id'), ''),
            NULLIF(BTRIM(environment.value ->> 'system_name'), ''),
            environment.key
        ) AS legacy_system,
        environment.value AS data
    FROM settings
    CROSS JOIN LATERAL jsonb_each(settings.data::jsonb -> 'environments') AS environment(key, value)
    WHERE settings.key = 'environment_settings'
),
resolved_environments AS (
    SELECT
        environment_id,
        BTRIM(REGEXP_REPLACE(LOWER(legacy_system), '[^a-z0-9]+', '-', 'g'), '-') AS system_id,
        data
    FROM legacy_environments
)
INSERT INTO environments (
    id, system_id, name, initial_prompt, site_url, runtime, access_policy, created_at
)
SELECT
    environment_id,
    system_id,
    environment_id,
    COALESCE(data ->> 'initial_prompt', ''),
    NULLIF(BTRIM(data ->> 'site_url'), ''),
    COALESCE(NULLIF(BTRIM(data ->> 'runtime'), ''), 'kubernetes'),
    data ->> 'access_policy',
    '1970-01-01T00:00:00Z'
FROM resolved_environments
WHERE system_id <> ''
ON CONFLICT (id) DO NOTHING;

-- System members predate the Systems table in legacy installs. Adopt every
-- member's stable id before adding the foreign key so existing deployments keep
-- their memberships intact.
INSERT INTO systems (id, name, workspace_id, created_at)
SELECT DISTINCT
    system_id,
    system_id,
    'legacy-unassigned',
    '1970-01-01T00:00:00Z'
FROM system_members
ON CONFLICT (id) DO NOTHING;

ALTER TABLE system_members
    ADD CONSTRAINT system_members_system_id_fkey
    FOREIGN KEY (system_id) REFERENCES systems(id);
