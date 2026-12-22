use super::*;

#[path = "evidence_tests/adapter_status.rs"]
/// Verifies evidence adapter-status projections.
mod adapter_status_tests;
#[path = "evidence_tests/manager_merge.rs"]
/// Verifies manager-status evidence projections.
mod manager_merge_tests;
#[path = "api_evidence_report_tests.rs"]
/// Verifies evidence report projections.
mod report_tests;
#[path = "evidence_tests/trace.rs"]
/// Verifies evidence trace projections.
mod trace_tests;
