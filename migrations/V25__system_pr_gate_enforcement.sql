-- Per-System switch for the PR gate. TRUE keeps today's behavior. FALSE makes the gate approve every pull request without a run.
ALTER TABLE systems ADD COLUMN IF NOT EXISTS pr_gate_enforcement BOOLEAN NOT NULL DEFAULT TRUE;
