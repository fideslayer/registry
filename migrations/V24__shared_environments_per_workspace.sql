-- Shared default environments belong to one workspace; only that workspace's owners edit them.
-- The table was never released, so it is recreated with no data carried over.
DROP TABLE IF EXISTS shared_environments;
CREATE TABLE shared_environments (
    workspace_id TEXT NOT NULL,
    environment_key TEXT NOT NULL,
    initial_prompt TEXT NOT NULL,
    created_at TEXT NOT NULL,
    PRIMARY KEY (workspace_id, environment_key)
);
