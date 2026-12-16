-- Per-System plan approval. agent: the agent approves its own test plan. person: reserved for a human, refused by the API for now.
ALTER TABLE systems ADD COLUMN IF NOT EXISTS plan_approval TEXT NOT NULL DEFAULT 'agent'
    CHECK (plan_approval IN ('agent', 'person'));

-- Test plans written before any Run exists. Approving a plan creates one Run per planned Flow.
CREATE TABLE IF NOT EXISTS run_plans (
    id TEXT PRIMARY KEY,
    system_id TEXT NOT NULL,
    github_repository_id TEXT NOT NULL,
    github_head_sha TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('planning', 'approved')),
    data TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS run_plans_commit_idx
    ON run_plans (system_id, github_repository_id, github_head_sha);
