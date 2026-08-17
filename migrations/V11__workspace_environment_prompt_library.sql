-- Workspace environment prompts are a literal reusable key/value library.
-- Migrate every legacy System-related environment into its System's Workspace,
-- then remove legacy JSON and relational ownership projections.
CREATE TABLE workspace_environment_prompts (
    workspace_id TEXT NOT NULL,
    environment_key TEXT NOT NULL,
    prompt TEXT NOT NULL CHECK (BTRIM(prompt) <> ''),
    PRIMARY KEY (workspace_id, environment_key),
    CHECK (BTRIM(workspace_id) <> ''),
    CHECK (BTRIM(environment_key) <> '')
);

INSERT INTO workspace_environment_prompts (workspace_id, environment_key, prompt)
SELECT s.workspace_id, e.id, BTRIM(e.initial_prompt)
FROM environments e
JOIN systems s ON s.id = e.system_id
WHERE BTRIM(e.initial_prompt) <> ''
ON CONFLICT (workspace_id, environment_key) DO UPDATE
SET prompt = EXCLUDED.prompt;

-- V4 converted legacy settings.environment_settings into relational rows. Remove
-- the old projection once those values have been copied into the workspace map.
DELETE FROM settings WHERE key = 'environment_settings';
DROP TABLE environments;
