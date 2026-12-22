-- Pull request gate values of one linked repository. NULL uses the value of the System, so no existing link changes.
ALTER TABLE system_github_repositories
    ADD COLUMN IF NOT EXISTS pr_gate_enforcement BOOLEAN,
    ADD COLUMN IF NOT EXISTS dismiss_stale_approvals BOOLEAN;
