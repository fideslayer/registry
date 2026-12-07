-- Per-System PR gate rule. agent_result keeps today's behavior; human_review needs a person's review.
ALTER TABLE systems ADD COLUMN IF NOT EXISTS pr_gate_approval TEXT NOT NULL DEFAULT 'agent_result'
    CHECK (pr_gate_approval IN ('agent_result', 'human_review'));
