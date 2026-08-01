#![allow(clippy::pub_use, reason = "service module exports API entry types")]
#![allow(
    clippy::missing_docs_in_private_items,
    reason = "module wiring is self-describing"
)]

use std::sync::Arc;

use axum::{
    body::Body,
    extract::{Path as AxumPath, State},
    http::{header, HeaderMap},
    response::Response,
    Json,
};
use serde_json::Value;
use uuid::Uuid;

#[path = "api.error.rs"]
mod api_error;
#[path = "routes/artifacts/artifacts.controller.rs"]
mod artifacts_route;
#[path = "api.comparison.rs"]
mod comparison;
#[path = "api.comparison.helpers.rs"]
mod comparison_helpers;
#[path = "routes/evidence/comparison.types.rs"]
mod comparison_types;
#[path = "routes/evidence/evidence.artifacts.rs"]
mod evidence_artifacts;
#[path = "routes/evidence/evidence.progress.rs"]
mod evidence_progress;
#[path = "routes/evidence/evidence.report.rs"]
mod evidence_report;
#[path = "routes/evidence/evidence.report_text.rs"]
mod evidence_report_text;
#[path = "routes/evidence/evidence.controller.rs"]
mod evidence_route;
#[path = "routes/evidence/evidence.service.rs"]
mod evidence_service;
#[path = "routes/evidence/evidence.trace.rs"]
mod evidence_trace;
#[path = "routes/evidence/evidence.types.rs"]
mod evidence_types;
#[path = "routes/flows/flows.controller.rs"]
mod flows_route;
#[path = "routes/flows/flows.service.rs"]
pub(crate) mod flows_route_service;
#[path = "routes/health/health.controller.rs"]
mod health_route;
#[path = "routes/mcp/mcp.controller.rs"]
mod mcp_route;
#[path = "routes/mcp/mcp.service.rs"]
mod mcp_service;
#[path = "routes/mcp/mcp.tools.rs"]
mod mcp_tools_impl;
#[path = "routes/mcp/mcp.types.rs"]
mod mcp_types;
#[path = "api.parallel.rs"]
/// Parallel-agent review helpers for the product API service.
mod parallel;
#[path = "api.parallel.policy.rs"]
mod parallel_policy;
#[path = "routes/parallel/parallel.types.rs"]
mod parallel_types;
#[path = "routes/release_checks/release_checks.controller.rs"]
mod release_checks_route;
#[path = "routes/release_checks/release_checks.types.rs"]
mod release_checks_types;
#[path = "routes/routes.service.rs"]
mod routes_service;
#[path = "routes/routes.state.rs"]
mod routes_state;
#[path = "routes/runs/runs.adapter.rs"]
mod run_adapter_types;
#[path = "routes/runs/runs.create.service.rs"]
mod run_create_service;
#[path = "routes/runs/runs.service.rs"]
mod run_request_types;
#[path = "routes/runs/runs.types.rs"]
mod run_types;
#[path = "routes/runs/runs.lifecycle.controller.rs"]
mod runs_lifecycle;
#[path = "routes/runs/runs.controller.rs"]
mod runs_route;
#[path = "routes/runs/runs.startup.service.rs"]
mod runs_startup;
#[path = "routes/runs/runs.status.service.rs"]
mod runs_status;
#[path = "routes/schedules/schedules.controller.rs"]
mod schedules_route;
#[path = "routes/schedules/schedules.time.rs"]
mod schedules_time;
#[path = "routes/schedules/schedules.types.rs"]
mod schedules_types;
#[path = "routes/settings/settings.controller.rs"]
mod settings_route;
#[path = "routes/settings/settings.types.rs"]
mod settings_types;
#[path = "routes/routes.storage.rs"]
mod storage_service;
#[path = "routes/evidence/trace.types.rs"]
mod trace_types;

pub(crate) use api_error::ApiError;
pub(crate) use artifacts_route::artifact;
#[cfg(test)]
pub(crate) use artifacts_route::recorded_artifact_file;
#[cfg(test)]
pub(crate) use comparison::inconclusive_comparison;
pub(crate) use comparison::run_comparison;
#[cfg(test)]
pub(crate) use comparison_helpers::comparison_key;
pub(crate) use comparison_types::{
    BaselineSelection, ComparisonEvidenceLink, ComparisonKey, ComparisonRunSummary,
    ComparisonStatus, ComparisonVerdict, MeaningfulChange, RecommendedAction, RunComparison,
};
pub(crate) use evidence_artifacts::{artifact_manifest, artifact_status};
pub(crate) use evidence_progress::run_progress;
pub(crate) use evidence_report::{artifact_summary, extract_artifacts};
pub(crate) use evidence_report_text::{describe_report, runtime_failure};
pub(crate) use evidence_route::get_evidence;
pub(crate) use evidence_service::adapter_status_snapshot;
pub(crate) use evidence_trace::{extract_logs, run_timeline, trace_review_status};
pub(crate) use evidence_types::{
    ArtifactPurpose, ArtifactReference, ArtifactRequirementLevel, ArtifactRetentionStatus,
    Evidence, EvidenceArtifactStatus, EvidenceArtifactSummary, EvidenceManager,
};
pub(crate) use flows_route::{create_flow, list_flows};
pub(crate) use flows_route_service::{CreateFlowRequest, EnvironmentRuntime, Flow, FlowEnvironment};
pub(crate) use health_route::health;
pub(crate) use mcp_route::mcp;
#[cfg(test)]
pub(crate) use mcp_service::mcp_tool_names;
pub(crate) use mcp_service::{mcp_tool_is_mutating, mcp_tools, validate_mcp_settings};
pub(crate) use mcp_tools_impl::{mcp_error, mcp_tool_call};
pub(crate) use mcp_types::{McpError, McpRequest, McpResponse, McpTool};
pub(crate) use parallel::{parallelism_review, parent_review_result};
pub(crate) use parallel_policy::agent_policy;
pub(crate) use parallel_types::{
    AgentOutcome, AgentPolicy, AgentRoleAssignment, ParallelismReview, ParallelismStatus,
    ParentReviewResult, ParentVerdict,
};
pub(crate) use release_checks_route::{create_release_check, list_release_checks};
#[cfg(test)]
pub(crate) use release_checks_route::release_check_status;
pub(crate) use release_checks_types::{CreateReleaseCheckRequest, ReleaseCheck, ReleaseCheckStatus};
pub use routes_service::Settings;
#[cfg(test)]
pub(crate) use routes_service::{langsmith_api_url, require_langsmith_api_key};
pub use routes_state::AppState;
pub(crate) use run_adapter_types::{AdapterArtifactStatus, AdapterHealth, AdapterJobStatus, AdapterStatusSnapshot};
#[cfg(test)]
pub(crate) use run_create_service::manager_start_payload;
pub(crate) use run_create_service::{create_run_for_flow, CreateRunOptions};
pub(crate) use run_request_types::{ReviewRequest, StartRunRequest, StopRequest};
pub(crate) use run_types::{ReviewDecision, Run, RunStatus, RunTrigger, StoredRun};
pub(crate) use runs_lifecycle::{
    archive_run, review_run, review_run_state, start_run, stop_run, stop_run_state, unarchive_run,
};
pub(crate) use runs_route::list_runs;
pub(crate) use runs_startup::{
    adapter_trace_context, adapter_trace_id, adapter_traceparent, empty_to_none, now_iso,
    startup_task, truncate,
};
#[cfg(test)]
pub(crate) use runs_status::{agent_report_score, infer_run_status, merge_from_manager};
pub(crate) use schedules_route::{
    create_schedule, list_schedules, pause_schedule, process_due_schedules, resume_schedule,
};
pub(crate) use schedules_time::{following_weekday_run, is_due, next_weekday_run};
pub(crate) use schedules_types::{
    CreateScheduleRequest, PauseScheduleRequest, Schedule, ScheduleCadence, ScheduleRunStatus,
    ScheduledOccurrence,
};
#[cfg(test)]
pub(crate) use settings_route::validate_environment_settings as validate_environment_settings_for_test;
pub(crate) use settings_route::{get_environment_settings, update_environment_settings};
pub(crate) use settings_types::EnvironmentSettings;
use storage_service::{init_db, load_environment_settings, load_flow, load_flows, load_release_checks, load_run, load_runs};
#[cfg(test)]
pub(crate) use storage_service::{
    init_db as init_db_for_test, load_environment_settings as load_environment_settings_for_test,
    load_release_checks as load_release_checks_for_test,
    save_environment_settings as save_environment_settings_for_test,
    save_flow as save_flow_for_test, save_release_check as save_release_check_for_test,
    save_run as save_run_for_test,
};
use storage_service::{load_schedule, load_schedules, save_environment_settings, save_flow, save_release_check, save_run, save_schedule};
pub(crate) use trace_types::{
    RemoteTraceExportStatus, RunProgressItem, RunProgressPhase, RunProgressState, RunTimelineEvent,
    TraceCorrelationStatus, TraceReviewStatus, TraceStatus,
};
