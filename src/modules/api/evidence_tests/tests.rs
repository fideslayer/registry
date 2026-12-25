use super::*;

#[path = "adapter_status.rs"]
/// Verifies evidence adapter-status projections.
mod adapter_status_tests;
#[path = "manager_merge.rs"]
/// Verifies manager-status evidence projections.
mod manager_merge_tests;
#[path = "progress_states.rs"]
/// Verifies run progress step states per run status.
mod progress_states_tests;
#[path = "../api_evidence_report_tests.rs"]
/// Verifies evidence report projections.
mod report_tests;
#[path = "run_plan_support.rs"]
/// Serves the evidence of a run with a saved plan for the run plan tests.
mod run_plan_support;
#[path = "run_plan.rs"]
/// Verifies the saved plan in the evidence Run.
mod run_plan_tests;
#[path = "trace.rs"]
/// Verifies evidence trace projections.
mod trace_tests;
