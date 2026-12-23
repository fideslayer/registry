-- The PR gate looks up the other commits of one pull request by repository and PR number.
-- Only Runs with GitHub context carry a PR number, so the index is partial.
CREATE INDEX IF NOT EXISTS runs_github_pr_number_idx
    ON runs (github_repository_id, github_pr_number)
    WHERE github_pr_number IS NOT NULL;
