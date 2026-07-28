use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard},
};

use axum::{
    body::Body,
    extract::{Path as AxumPath, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use chrono::Utc;
use reqwest::Client;
use rusqlite::Connection;
use serde::Serialize;
use serde_json::Value;
use thiserror::Error;
use uuid::Uuid;

/// Artifact file download route handlers for the product API service.
#[path = "routes/artifacts/artifacts.controller.rs"]
mod artifacts_route;
/// Evidence route handlers for the product API service.
#[path = "routes/evidence/evidence.controller.rs"]
mod evidence_route;
/// Evidence service helpers for bundle summaries and timeline projection.
#[path = "routes/evidence/evidence.service.rs"]
mod evidence_service;
/// Flow route handlers for the product API service.
#[path = "routes/flows/flows.controller.rs"]
mod flows_route;
/// Flow DTOs for the product API flow routes.
#[path = "routes/flows/flows.service.rs"]
mod flows_route_service;
/// Health route handlers for the product API service.
#[path = "routes/health/health.controller.rs"]
mod health_route;
#[path = "api.parallel.rs"]
/// Bounded parallel-agent and comparison helpers for the product API service.
mod parallel;
/// Shared run, flow, evidence, and comparison DTOs for API route modules.
#[path = "routes/runs/runs.service.rs"]
mod route_types;
/// API route bootstrap settings.
#[path = "routes/routes.service.rs"]
mod routes_service;
/// Run route handlers and manager-status merge logic for the product API service.
#[path = "routes/runs/runs.controller.rs"]
mod runs_route;
/// `SQLite` persistence helpers for API route modules.
#[path = "routes/routes.storage.rs"]
mod storage_service;

pub(crate) use artifacts_route::artifact;
pub(crate) use evidence_route::get_evidence;
pub(crate) use evidence_service::{
    artifact_summary, describe_report, extract_artifacts, extract_logs, run_timeline,
    runtime_failure, trace_review_status,
};
pub(crate) use flows_route::{create_flow, list_flows};
pub(crate) use flows_route_service::{CreateFlowRequest, Flow};
pub(crate) use health_route::health;
pub(crate) use parallel::{agent_policy, parallelism_review, parent_review_result, run_comparison};
#[cfg(test)]
pub(crate) use parallel::{comparison_key, inconclusive_comparison};
#[cfg(test)]
pub(crate) use runs_route::{agent_report_score, infer_run_status, merge_from_manager};
pub(crate) use runs_route::{
    archive_run, list_runs, review_run, start_run, stop_run, unarchive_run,
};
/// API service settings type.
pub type Settings = routes_service::Settings;
pub(crate) use route_types::{
    AgentOutcome, AgentPolicy, AgentRoleAssignment, BaselineSelection, ComparisonEvidenceLink,
    ComparisonKey, ComparisonRunSummary, ComparisonStatus, ComparisonVerdict, Evidence,
    EvidenceArtifactStatus, EvidenceArtifactSummary, EvidenceManager, MeaningfulChange,
    ParallelismReview, ParallelismStatus, ParentReviewResult, ParentVerdict, RecommendedAction,
    RemoteTraceExportStatus, ReviewRequest, Run, RunComparison, RunStatus, RunTimelineEvent,
    StopRequest, StoredRun, TraceCorrelationStatus, TraceReviewStatus, TraceStatus,
};
#[cfg(test)]
use routes_service::{langsmith_api_url, require_langsmith_api_key};

use storage_service::{init_db, load_flow, load_flows, load_run, load_runs, save_flow, save_run};

/// App state data used by the product API server.
pub struct AppState {
    /// Db value for this API data type.
    db: Mutex<Connection>,
    /// Settings value for this API data type.
    settings: Settings,
    /// Client value for this API data type.
    client: Client,
}

impl AppState {
    /// Creates application state and initializes local storage.
    ///
    /// # Errors
    ///
    /// Returns an error if required directories cannot be created, the
    /// database cannot be opened, or schema initialization fails.
    pub fn new(settings: Settings) -> Result<Self, ApiError> {
        if let Some(parent) = settings.database_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::create_dir_all(&settings.artifacts_dir)?;
        let db = Connection::open(&settings.database_path)?;
        init_db(&db)?;
        Ok(Self {
            db: Mutex::new(db),
            settings,
            client: Client::new(),
        })
    }

    /// Locks the database connection, logging the poison error instead of
    /// discarding it if a previous panic while holding the lock poisoned it.
    ///
    /// # Errors
    ///
    /// Returns `ApiError::StatePoisoned` if the lock is poisoned.
    fn lock_db(&self) -> Result<MutexGuard<'_, Connection>, ApiError> {
        self.db.lock().map_err(|poisoned| {
            eprintln!("state db mutex poisoned: {poisoned}");
            ApiError::StatePoisoned
        })
    }
}

/// Startup task operation for the product API server.
fn startup_task(flow: &Flow, run: &Run) -> Value {
    let policy = agent_policy(flow, run);
    serde_json::json!({
        "prompt": flow.goal,
        "target_url": flow.target_url,
        "auth_hint": flow.auth_hint,
        "success_hint": flow.success_hint,
        "report_template": flow.report_template,
        "agent_policy": policy,
        "flow_id": flow.id,
        "flow_name": flow.name,
        "run_id": run.id,
        "artifacts_dir": "/artifacts",
        "trace_context": adapter_trace_context(flow, run)
    })
}

/// Adapter trace context operation for the product API server.
fn adapter_trace_context(flow: &Flow, run: &Run) -> Value {
    serde_json::json!({
        "run_id": run.id,
        "flow_id": flow.id,
        "trace_id": adapter_trace_id(&run.id),
        "traceparent": adapter_traceparent(&run.id),
        "span_audience": "timeline",
        "local_trace_artifact": "/artifacts/full-trace.jsonl"
    })
}

/// Adapter trace id operation for the product API server.
fn adapter_trace_id(run_id: &str) -> String {
    let compact = run_id
        .chars()
        .filter(|character| {
            character.is_ascii_digit() || matches!(character, 'a'..='f' | 'A'..='F')
        })
        .map(|character| character.to_ascii_lowercase())
        .collect::<String>();
    format!("{compact:0<32}").chars().take(32).collect()
}

/// Adapter traceparent operation for the product API server.
fn adapter_traceparent(run_id: &str) -> String {
    format!("00-{}-0000000000000001-01", adapter_trace_id(run_id))
}

/// Now iso operation for the product API server.
fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

/// Empty to none operation for the product API server.
fn empty_to_none(value: Option<String>) -> Option<String> {
    value.and_then(|item| {
        let trimmed = item.trim().to_string();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        }
    })
}

/// Truncate operation for the product API server.
fn truncate(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}

#[derive(Debug, Error)]
/// Api error states used by the product API server.
pub enum ApiError {
    #[error("configuration error: {0}")]
    /// Configuration state for this API enum.
    Configuration(String),
    #[error("bad request: {0}")]
    /// Bad request state for this API enum.
    BadRequest(String),
    #[error("not found")]
    /// Not found state for this API enum.
    NotFound,
    #[error("application state lock is poisoned")]
    /// State poisoned state for this API enum.
    StatePoisoned,
    #[error(transparent)]
    /// Io state for this API enum.
    Io(#[from] std::io::Error),
    #[error(transparent)]
    /// Db state for this API enum.
    Db(#[from] rusqlite::Error),
    #[error(transparent)]
    /// Serde state for this API enum.
    Serde(#[from] serde_json::Error),
    #[error(transparent)]
    /// Http state for this API enum.
    Http(#[from] reqwest::Error),
}

#[derive(Debug, Serialize)]
/// Error response data used by the product API server.
struct ErrorResponse {
    /// Error value for this API data type.
    error: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match self {
            ApiError::BadRequest(_) | ApiError::Serde(_) => StatusCode::BAD_REQUEST,
            ApiError::NotFound => StatusCode::NOT_FOUND,
            ApiError::Configuration(_)
            | ApiError::StatePoisoned
            | ApiError::Io(_)
            | ApiError::Db(_)
            | ApiError::Http(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (
            status,
            Json(ErrorResponse {
                error: self.to_string(),
            }),
        )
            .into_response()
    }
}

#[cfg(test)]
#[path = "api_service_tests.rs"]
mod tests;
