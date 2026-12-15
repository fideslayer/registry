-- How each Run, Run review and Report write arrived. One row per record; read only by the action_origin module.
CREATE TABLE IF NOT EXISTS action_origins (
    record_type TEXT NOT NULL CHECK (record_type IN ('run', 'run_review', 'report')),
    record_id TEXT NOT NULL,
    channel TEXT NOT NULL DEFAULT 'unknown' CHECK (channel IN ('ui', 'mcp', 'api', 'unknown')),
    credential_type TEXT NOT NULL DEFAULT 'unknown'
        CHECK (credential_type IN ('session', 'mcp_oauth', 'api_token', 'unknown')),
    client TEXT NOT NULL DEFAULT '-',
    actor TEXT NOT NULL DEFAULT 'unverified' CHECK (actor IN ('person_verified', 'unverified')),
    subject TEXT NOT NULL,
    created_at TEXT NOT NULL,
    PRIMARY KEY (record_type, record_id)
);
