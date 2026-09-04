-- Replace the former grouped-run storage name with the canonical Run Suite name.
ALTER TABLE validations RENAME TO run_suites;

-- Merge previously duplicated release-check records into the canonical table.
INSERT INTO run_suites (id, data, created_at)
SELECT id, data, created_at
FROM release_checks
ON CONFLICT (id) DO NOTHING;

DROP TABLE release_checks;
