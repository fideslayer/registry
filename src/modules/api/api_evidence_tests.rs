use super::*;

#[path = "api_evidence_report_tests.rs"]
/// Verifies evidence report projections.
mod report_tests;
#[path = "api_evidence_trace_tests.rs"]
/// Verifies evidence trace projections.
mod trace_tests;
#[path = "api_evidence_adapter_status_tests.rs"]
/// Verifies evidence adapter-status projections.
mod adapter_status_tests;
#[path = "api_evidence_manager_merge_tests.rs"]
/// Verifies manager-status evidence projections.
mod manager_merge_tests;
