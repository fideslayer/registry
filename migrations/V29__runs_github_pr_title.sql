-- Pull request title recorded with the GitHub context of a Run. NULL when the caller sent none.
ALTER TABLE runs ADD COLUMN IF NOT EXISTS github_pr_title TEXT;
