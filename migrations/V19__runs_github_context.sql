-- GitHub pull request context recorded when a Run is created from the GitHub Action.
-- Columns stay NULL for runs created without that context.
ALTER TABLE runs ADD COLUMN IF NOT EXISTS github_repository_id TEXT;
ALTER TABLE runs ADD COLUMN IF NOT EXISTS github_repository TEXT;
ALTER TABLE runs ADD COLUMN IF NOT EXISTS github_pr_number BIGINT;
ALTER TABLE runs ADD COLUMN IF NOT EXISTS github_head_sha TEXT;

CREATE INDEX IF NOT EXISTS runs_github_head_sha_idx
    ON runs (github_repository_id, github_head_sha)
    WHERE github_head_sha IS NOT NULL;
