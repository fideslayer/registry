#![allow(clippy::pub_use, reason = "service module exports API entry types")]

use std::{path::PathBuf, sync::Arc};

use axum::{
    body::Body,
    extract::{Path as AxumPath, State},
    http::{header, HeaderMap},
    response::Response,
    Json,
};
use serde_json::Value;
use uuid::Uuid;

/// API error mapping for product API routes.
#[path = "api.error.rs"]
mod api_error;
/// Artifact file download route handlers for the product API service.
#[path = "routes/artifacts/artifacts.controller.rs"]
mod artifacts_route;
/// Run comparison helpers for the product API service.
#[path = "api.comparison.rs"]
mod comparison;
/// Run comparison helper internals for the product API service.
#[path = "api.comparison.helpers.rs"]
mod comparison_helpers;
/// Comparison DTOs for API route modules.
#[path = "routes/evidence/comparison.types.rs"]
mod comparison_types;
/// Evidence artifact manifest helpers.
#[path = "routes/evidence/evidence.artifacts.rs"]
mod evidence_artifacts;
/// Evidence goal-language progress helpers.
#[path = "routes/evidence/evidence.progress.rs"]
mod evidence_progress;
/// Evidence service helpers for bundle summaries.
#[path = "routes/evidence/evidence.report.rs"]
mod evidence_report;
/// Evidence report text helpers.
#[path = "routes/evidence/evidence.report_text.rs"]
mod evidence_report_text;
/// Evidence route handlers for the product API service.
#[path = "routes/evidence/evidence.controller.rs"]
mod evidence_route;
/// Evidence adapter status helpers for route modules.
#[path = "routes/evidence/evidence.service.rs"]
mod evidence_service;
/// Evidence timeline and trace status helpers.
#[path = "routes/evidence/evidence.trace.rs"]
mod evidence_trace;
/// Evidence DTOs for API route modules.
#[path = "routes/evidence/evidence.types.rs"]
mod evidence_types;
/// Flow route handlers for the product API service.
#[path = "routes/flows/flows.controller.rs"]
mod flows_route;
/// Flow DTOs for the product API flow routes.
#[path = "routes/flows/flows.service.rs"]
mod flows_route_service;
/// Health route handlers for the product API service.
#[path = "routes/health/health.controller.rs"]
mod health_route;
/// Centralized MCP route handlers.
#[path = "routes/mcp/mcp.controller.rs"]
mod mcp_route;
/// Centralized MCP tool policy helpers.
#[path = "routes/mcp/mcp.service.rs"]
mod mcp_service;
/// Centralized MCP tool implementations.
#[path = "routes/mcp/mcp.tools.rs"]
mod mcp_tools_impl;
/// Centralized MCP DTOs.
#[path = "routes/mcp/mcp.types.rs"]
mod mcp_types;
#[path = "api.parallel.rs"]
/// Parallel-agent review helpers for the product API service.
mod parallel;
/// Parallel-agent policy helpers for the product API service.
#[path = "api.parallel.policy.rs"]
mod parallel_policy;
/// Parallel-agent DTOs for API route modules.
#[path = "routes/parallel/parallel.types.rs"]
mod parallel_types;
/// API route bootstrap settings.
#[path = "routes/routes.service.rs"]
mod routes_service;
/// API route application state.
#[path = "routes/routes.state.rs"]
mod routes_state;
/// Run adapter/runtime status DTOs for API route modules.
#[path = "routes/runs/runs.adapter.rs"]
mod run_adapter_types;
/// Shared run creation path for manual and scheduled runs.
#[path = "routes/runs/runs.create.service.rs"]
mod run_create_service;
/// Run request DTOs for API route modules.
#[path = "routes/runs/runs.service.rs"]
mod run_request_types;
/// Run DTOs for API route modules.
#[path = "routes/runs/runs.types.rs"]
mod run_types;
/// Run lifecycle route handlers for the product API service.
#[path = "routes/runs/runs.lifecycle.controller.rs"]
mod runs_lifecycle;
/// Run list route handlers for the product API service.
#[path = "routes/runs/runs.controller.rs"]
mod runs_route;
/// Run startup payload and utility helpers for the product API service.
#[path = "routes/runs/runs.startup.service.rs"]
mod runs_startup;
/// Run manager-status merge helpers for the product API service.
#[path = "routes/runs/runs.status.service.rs"]
mod runs_status;
/// Schedule route handlers for the product API service.
#[path = "routes/schedules/schedules.controller.rs"]
mod schedules_route;
/// Schedule time helpers for the product API service.
#[path = "routes/schedules/schedules.time.rs"]
mod schedules_time;
/// Schedule DTOs for API route modules.
#[path = "routes/schedules/schedules.types.rs"]
mod schedules_types;
/// `SQLite` persistence helpers for API route modules.
#[path = "routes/routes.storage.rs"]
mod storage_service;
/// Trace DTOs for API route modules.
#[path = "routes/evidence/trace.types.rs"]
mod trace_types;

pub(crate) use api_error::ApiError;
pub(crate) use artifacts_route::artifact;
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
pub(crate) use flows_route_service::{CreateFlowRequest, Flow, FlowEnvironment};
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
pub use routes_service::Settings;
#[cfg(test)]
pub(crate) use routes_service::{langsmith_api_url, require_langsmith_api_key};
pub use routes_state::AppState;
pub(crate) use run_adapter_types::{
    AdapterArtifactStatus, AdapterHealth, AdapterJobStatus, AdapterStatusSnapshot,
};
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
use storage_service::{init_db, load_flow, load_flows, load_run, load_runs};
use storage_service::{load_schedule, load_schedules, save_flow, save_run, save_schedule};
pub(crate) use trace_types::{
    RemoteTraceExportStatus, RunProgressItem, RunProgressPhase, RunProgressState, RunTimelineEvent,
    TraceCorrelationStatus, TraceReviewStatus, TraceStatus,
};
