-- Environments are named agent-prompt inputs for Runs. Authorization is owned by Auth Service at the System boundary.
ALTER TABLE environments DROP COLUMN IF EXISTS access_policy;
