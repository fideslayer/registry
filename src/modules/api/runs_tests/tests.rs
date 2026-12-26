use super::*;

#[path = "../runs/plan/test_support.rs"]
/// Builds plans for tests.
pub(crate) mod plan_test_support;
#[path = "../runs/plan/area_tests.rs"]
/// Verifies draft, accept and not-applicable changes of a plan area.
mod run_plan_area_tests;
#[path = "../runs/plan/build_tests.rs"]
/// Verifies plan validation and the decision of each area.
mod run_plan_build_tests;
#[path = "../runs/review/rest_tests.rs"]
/// Verifies a REST review records the reviewer kind.
mod run_review_rest_tests;
#[path = "../runs/review/storage_tests.rs"]
/// Verifies persisted review decisions deserialize correctly.
mod run_review_storage_tests;
#[path = "../runs/review/reviewer_rules_tests.rs"]
/// Verifies who may approve and how the reviewer is reported.
mod run_reviewer_rules_tests;
#[path = "../runs/startup_payload_tests.rs"]
/// Verifies run startup task payload construction.
mod run_startup_payload_tests;
#[path = "../runs/status_inference_tests.rs"]
/// Verifies run status inference and stored-run compatibility.
mod run_status_inference_tests;
#[path = "../runs/trace_context_tests.rs"]
/// Verifies adapter-owned trace context reaches startup tasks.
mod run_trace_context_tests;
#[path = "../runs/result_contract_tests.rs"]
/// Verifies the submit-result route and MCP tool are published.
mod runs_result_contract_tests;
#[path = "result.rs"]
/// Verifies local-agent result validation and application.
mod runs_result_tests;
#[path = "soft_delete_lock.rs"]
/// Verifies the locked soft delete and the Flow check under the row lock.
mod runs_soft_delete_lock_tests;
