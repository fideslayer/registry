-- Link one Registry System to one GitHub repository. GitHub's numeric id stays stable across renames.
-- The id is not unique: any caller can name any repository, so the gate must
-- always read the link from the System path, never look a System up by repository id.
CREATE TABLE IF NOT EXISTS system_github_repositories (
    system_id UUID PRIMARY KEY REFERENCES systems(id),
    github_repository_id TEXT NOT NULL,
    repository TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS system_github_repositories_repository_id_idx
    ON system_github_repositories (github_repository_id);
