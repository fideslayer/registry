-- Per-System choice, like GitHub's "Dismiss stale pull request approvals when new commits are pushed".
-- TRUE keeps today's behavior: a new commit needs its own approved Run.
ALTER TABLE systems ADD COLUMN IF NOT EXISTS dismiss_stale_approvals BOOLEAN NOT NULL DEFAULT TRUE;
