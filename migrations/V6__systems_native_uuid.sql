-- Convert the Registry System identity and all relational references to native UUID.
-- md5 is deterministic and available in every supported PostgreSQL installation. The
-- temporary mapping is also used to preserve persisted compatibility projections.
CREATE TEMP TABLE system_id_mapping (
    old_id TEXT PRIMARY KEY,
    new_id UUID NOT NULL UNIQUE
);

INSERT INTO system_id_mapping (old_id, new_id)
SELECT id, md5(id)::uuid
FROM systems;

ALTER TABLE environments DROP CONSTRAINT IF EXISTS environments_system_id_fkey;
ALTER TABLE system_members DROP CONSTRAINT IF EXISTS system_members_system_id_fkey;

UPDATE flows AS flow
SET data = jsonb_set(
    flow.data::jsonb,
    '{system_id}',
    to_jsonb(mapping.new_id::text),
    false
)::text
FROM system_id_mapping AS mapping
WHERE flow.data::jsonb ->> 'system_id' = mapping.old_id;

UPDATE schedules AS schedule
SET data = jsonb_set(
    schedule.data::jsonb,
    '{system_id}',
    to_jsonb(mapping.new_id::text),
    false
)::text
FROM system_id_mapping AS mapping
WHERE schedule.data::jsonb ->> 'system_id' = mapping.old_id;

WITH projections AS (
    SELECT
        setting.key,
        jsonb_object_agg(
            environment.key,
            CASE
                WHEN mapping.new_id IS NULL THEN environment.value
                ELSE jsonb_set(
                    environment.value,
                    '{system_id}',
                    to_jsonb(mapping.new_id::text),
                    false
                )
            END
        ) AS environments
    FROM settings AS setting
    CROSS JOIN LATERAL jsonb_each(setting.data::jsonb -> 'environments') AS environment(key, value)
    LEFT JOIN system_id_mapping AS mapping ON environment.value ->> 'system_id' = mapping.old_id
    WHERE setting.key = 'environment_settings'
      AND setting.data::jsonb ? 'environments'
    GROUP BY setting.key
)
UPDATE settings AS setting
SET data = jsonb_set(
    setting.data::jsonb,
    '{environments}',
    projections.environments,
    false
)::text
FROM projections
WHERE setting.key = projections.key;

ALTER TABLE systems
    ALTER COLUMN id TYPE UUID USING md5(id)::uuid;
ALTER TABLE environments
    ALTER COLUMN system_id TYPE UUID USING md5(system_id)::uuid;
ALTER TABLE system_members
    ALTER COLUMN system_id TYPE UUID USING md5(system_id)::uuid;

ALTER TABLE environments
    ADD CONSTRAINT environments_system_id_fkey
    FOREIGN KEY (system_id) REFERENCES systems(id);
ALTER TABLE system_members
    ADD CONSTRAINT system_members_system_id_fkey
    FOREIGN KEY (system_id) REFERENCES systems(id);

DROP TABLE system_id_mapping;
