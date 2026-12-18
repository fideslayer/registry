-- The plan a Run saves before it can pass review: changed areas mapped to covering Flows. One row per Run.
CREATE TABLE IF NOT EXISTS run_plans (
    run_id TEXT PRIMARY KEY,
    plan TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
