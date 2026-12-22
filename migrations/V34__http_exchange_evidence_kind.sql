-- Allow the http_exchange evidence kind for API and curl steps.
ALTER TABLE flow_evidence_requirements DROP CONSTRAINT IF EXISTS flow_evidence_requirements_kind_check;
ALTER TABLE flow_evidence_requirements ADD CONSTRAINT flow_evidence_requirements_kind_check
    CHECK (kind IN ('screenshot', 'build_log', 'test_summary', 'http_exchange', 'text'));
