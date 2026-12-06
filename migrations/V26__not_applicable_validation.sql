-- Workspace switch for "not applicable" PR validation. A missing row means OFF.
CREATE TABLE IF NOT EXISTS workspace_validation_settings (
    workspace_id TEXT PRIMARY KEY,
    allow_not_applicable_validation BOOLEAN NOT NULL DEFAULT FALSE,
    updated_by TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- One "not applicable" record per pull request head commit. Read by the validation check.
CREATE TABLE IF NOT EXISTS pr_not_applicable_records (
    repository_id TEXT NOT NULL,
    pr_number BIGINT NOT NULL,
    head_sha TEXT NOT NULL,
    system_id TEXT NOT NULL,
    reason TEXT NOT NULL,
    recorded_by TEXT NOT NULL,
    recorded_at TEXT NOT NULL,
    PRIMARY KEY (repository_id, pr_number, head_sha)
);
