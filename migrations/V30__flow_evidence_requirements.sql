-- Evidence a Flow requires from each step. Steps without it cannot pass.
CREATE TABLE IF NOT EXISTS flow_evidence_requirements (
    flow_id TEXT NOT NULL REFERENCES flows(id) ON DELETE CASCADE,
    step_key TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('screenshot', 'build_log', 'test_summary', 'text')),
    PRIMARY KEY (flow_id, step_key, kind)
);
