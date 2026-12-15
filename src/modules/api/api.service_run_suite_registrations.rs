use super::{
    ApiError, AppState, Arc, CreateRunOptions, CreateRunSuiteRequest, EnvironmentRef,
    EnvironmentSettings, Flow, FlowReport, FlowReportVerdict, Json, ReviewDecision, Run, RunStatus, RunSuite, RunSuiteStatus,
    RunSuiteSynthesis, StartRunSuiteRequest, StartRunSuiteResponse, State, StepStatus, StoredRun, Uuid,
    create_stored_run_for_flow, evidence_matrix, load_environment_settings, load_flow, load_flows,
    load_run_suites, load_runs, normalized_system_id, now_iso, require_system_action,
    required_flow_system_id, run_suite_status, run_suite_synthesis, save_run_suite, truncate,
};

#[path = "routes/run_suites/create/controller.rs"]
/// Provides internal `Run Suites_create_controller` behavior.
pub(crate) mod run_suites_create_controller;
#[path = "routes/run_suites/create/service.rs"]
/// Provides internal `Run Suites_create_service` behavior.
pub(crate) mod run_suites_create_service;
#[path = "routes/run_suites/list/controller.rs"]
/// Provides internal `Run Suites_list_controller` behavior.
pub(crate) mod run_suites_list_controller;
#[path = "routes/run_suites/list/service.rs"]
/// Provides internal `Run Suites_list_service` behavior.
pub(crate) mod run_suites_list_service;
#[path = "routes/run_suites/run_suites.start_environment.rs"]
/// Provides System Environment Run Suite for grouped `RunSuite` runs.
pub(crate) mod run_suites_start_environment;
#[path = "routes/run_suites/run_suites.start.execution.rs"]
/// Executes grouped `RunSuite` runs for selected Flows.
pub(crate) mod run_suites_start_execution;
#[path = "routes/run_suites/run_suites.start_response.rs"]
/// Projects grouped `RunSuite` trigger results into persisted and response records.
pub(crate) mod run_suites_start_response;
#[cfg(test)]
#[path = "routes/run_suites/run_suites.start_openapi_tests.rs"]
/// Verifies `OpenAPI` response contracts for `RunSuite`-start aliases.
pub(crate) mod run_suites_start_openapi_tests;
#[path = "routes/run_suites/run_suites.start.rs"]
/// Provides internal `Run Suites_start` behavior.
pub(crate) mod run_suites_start;
#[path = "routes/run_suites/run_suites.synthesis.attached_runs.rs"]
/// Selects attached Run Suite children for synthesis.
pub(crate) mod run_suites_synthesis_attached_runs;
#[path = "routes/run_suites/run_suites.synthesis.conclusions.rs"]
/// Produces Run Suite synthesis conclusions.
pub(crate) mod run_suites_synthesis_conclusions;
#[path = "routes/run_suites/run_suites.synthesis.findings.rs"]
/// Produces Run Suite synthesis findings.
pub(crate) mod run_suites_synthesis_findings;
#[path = "routes/run_suites/run_suites.synthesis.flows.rs"]
/// Projects per-Flow results for the Run Suite report.
pub(crate) mod run_suites_synthesis_flows;
#[path = "routes/run_suites/run_suites.synthesis.rs"]
/// Provides internal `Run Suites_synthesis` behavior.
pub(crate) mod run_suites_synthesis;
#[path = "routes/run_suites/run_suites.types.rs"]
/// Provides internal `Run Suites_types` behavior.
pub(crate) mod run_suites_types;
