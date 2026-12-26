-- Allow the video evidence kind.
ALTER TABLE flow_evidence_requirements DROP CONSTRAINT IF EXISTS flow_evidence_requirements_kind_check;
ALTER TABLE flow_evidence_requirements ADD CONSTRAINT flow_evidence_requirements_kind_check
    CHECK (kind IN ('screenshot', 'video', 'build_log', 'test_summary', 'http_exchange', 'text'));
