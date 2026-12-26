-- Allow the video evidence kind, and keep uploaded files in the database: the disk of a Cloud Run
-- instance does not outlive the instance and other instances cannot read it.
ALTER TABLE flow_evidence_requirements DROP CONSTRAINT IF EXISTS flow_evidence_requirements_kind_check;
ALTER TABLE flow_evidence_requirements ADD CONSTRAINT flow_evidence_requirements_kind_check
    CHECK (kind IN ('screenshot', 'video', 'build_log', 'test_summary', 'http_exchange', 'text'));
ALTER TABLE run_artifacts ADD COLUMN IF NOT EXISTS data BYTEA;
