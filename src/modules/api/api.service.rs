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
use rusqlite::{params, Connection, OptionalExtension};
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
/// Flow route handlers for the product API service.
#[path = "routes/flows/flows.controller.rs"]
mod flows_route;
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

pub(crate) use artifacts_route::artifact;
pub(crate) use evidence_route::get_evidence;
use evidence_route::is_langsmith_trace_url;
pub(crate) use flows_route::{create_flow, list_flows};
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
    ComparisonKey, ComparisonRunSummary, ComparisonStatus, ComparisonVerdict, CreateFlowRequest,
    Evidence, EvidenceArtifactStatus, EvidenceArtifactSummary, EvidenceManager, Flow,
    MeaningfulChange, ParallelismReview, ParallelismStatus, ParentReviewResult, ParentVerdict,
    RecommendedAction, RemoteTraceExportStatus, ReviewRequest, Run, RunComparison, RunStatus,
    RunTimelineEvent, StopRequest, StoredRun, TraceCorrelationStatus, TraceReviewStatus,
    TraceStatus,
};
#[cfg(test)]
use routes_service::{langsmith_api_url, require_langsmith_api_key};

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

/// Extract artifacts operation for the product API server.
fn extract_artifacts(current: Option<&Value>, last_result: Option<&Value>) -> Vec<Value> {
    current
        .and_then(|value| value.get("artifacts"))
        .or_else(|| last_result.and_then(|value| value.get("container")?.get("artifacts")))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// Artifact summary operation for the product API server.
fn artifact_summary(artifacts: &[Value], failure: Option<&Value>) -> Vec<EvidenceArtifactSummary> {
    [
        (
            "trace",
            "Runtime trace",
            "The bridge did not persist the full runtime trace.",
        ),
        (
            "log",
            "Agent log",
            "The manager did not persist the agent log tail.",
        ),
        (
            "playwright-trace",
            "Playwright trace",
            "No Playwright trace was captured for this run.",
        ),
        (
            "screenshot",
            "Screenshots",
            "No standalone screenshots were captured for this run.",
        ),
    ]
    .into_iter()
    .map(|(kind, label, fallback_reason)| {
        artifact_summary_item(artifacts, failure, kind, label, fallback_reason)
    })
    .collect()
}

/// Artifact summary item operation for the product API server.
fn artifact_summary_item(
    artifacts: &[Value],
    failure: Option<&Value>,
    kind: &str,
    label: &str,
    fallback_reason: &str,
) -> EvidenceArtifactSummary {
    let artifact = artifacts
        .iter()
        .find(|artifact| artifact.get("kind").and_then(Value::as_str) == Some(kind));
    let url = artifact
        .and_then(|artifact| artifact.get("url"))
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let status = if artifact.is_some() {
        EvidenceArtifactStatus::Ready
    } else {
        EvidenceArtifactStatus::Missing
    };
    let reason = (status == EvidenceArtifactStatus::Missing)
        .then(|| missing_artifact_reason(failure, kind, fallback_reason));
    EvidenceArtifactSummary {
        kind: kind.to_string(),
        label: label.to_string(),
        status,
        url,
        reason,
    }
}

/// Missing artifact reason operation for the product API server.
fn missing_artifact_reason(failure: Option<&Value>, kind: &str, fallback_reason: &str) -> String {
    if kind == "playwright-trace" {
        return failure
            .and_then(|value| value.get("browser_trace_reason"))
            .and_then(Value::as_str)
            .unwrap_or(fallback_reason)
            .to_string();
    }
    fallback_reason.to_string()
}

/// Describe report operation for the product API server.
fn describe_report(current: Option<&Value>, last_result: Option<&Value>) -> Option<String> {
    if let Some(current) = current {
        return Some(describe_snapshot(current));
    }
    last_result.map(|result| {
        let final_reason = result
            .get("final_reason")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        let failure = runtime_failure(result).map(describe_runtime_failure);
        let snapshot = result
            .get("container")
            .map(describe_snapshot)
            .unwrap_or_default();
        let logs = result
            .get("container")
            .and_then(extract_logs)
            .unwrap_or_default()
            .join("\n");
        [
            format!("final reason: {final_reason}"),
            failure.unwrap_or_default(),
            snapshot,
            logs,
        ]
        .into_iter()
        .filter(|part| !part.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
    })
}

/// Runtime failure operation for the product API server.
fn runtime_failure(result: &Value) -> Option<&Value> {
    result.get("failure").filter(|value| !value.is_null())
}

/// Describe runtime failure operation for the product API server.
fn describe_runtime_failure(failure: &Value) -> String {
    let reason = failure
        .get("reason")
        .and_then(Value::as_str)
        .unwrap_or("Agent failed before browser tools ran");
    let category = failure
        .get("category")
        .and_then(Value::as_str)
        .unwrap_or("runtime_failure");
    let trace_reason = failure
        .get("browser_trace_reason")
        .and_then(Value::as_str)
        .unwrap_or("No Playwright trace was produced because the browser flow never ran.");
    let evidence = failure.get("evidence").and_then(Value::as_str);

    [
        format!("failure: {reason}"),
        format!("category: {category}"),
        trace_reason.to_string(),
        evidence
            .map(|value| format!("evidence: {value}"))
            .unwrap_or_default(),
    ]
    .into_iter()
    .filter(|part| !part.trim().is_empty())
    .collect::<Vec<_>>()
    .join("\n")
}

/// Describe snapshot operation for the product API server.
fn describe_snapshot(snapshot: &Value) -> String {
    let name = snapshot
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let image = snapshot
        .get("image")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let status = snapshot
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("unknown");
    let running = snapshot
        .get("running")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let command = snapshot
        .get("command_line")
        .and_then(Value::as_str)
        .unwrap_or("");
    let exit = snapshot
        .get("exit_code")
        .and_then(Value::as_i64)
        .map_or_else(|| "n/a".to_string(), |code| code.to_string());
    [
        format!("container {name} ({image})"),
        format!(
            "status: {status}{}",
            if running { " (running)" } else { "" }
        ),
        format!("command: {command}"),
        format!("exit code: {exit}"),
    ]
    .join("\n")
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

/// Trace review status operation for the product API server.
fn trace_review_status(
    stored: &StoredRun,
    artifacts: &[Value],
    langsmith: Option<&Value>,
) -> TraceReviewStatus {
    let trace_artifact = artifacts
        .iter()
        .find(|artifact| artifact.get("kind").and_then(Value::as_str) == Some("trace"));
    let local_trace_ready = trace_artifact.is_some();
    let trace_status = if local_trace_ready {
        TraceStatus::Available
    } else if stored.manager_current.is_some() {
        TraceStatus::Partial
    } else {
        TraceStatus::Unavailable
    };
    let trace_status_reason = match trace_status {
        TraceStatus::Available => None,
        TraceStatus::Partial => Some("local trace capture is still in progress".to_string()),
        TraceStatus::Unavailable => {
            Some("local full-trace.jsonl artifact is unavailable".to_string())
        }
    };
    let remote_available = langsmith
        .and_then(|value| value.get("url"))
        .and_then(Value::as_str)
        .is_some_and(is_langsmith_trace_url);
    let remote_trace_export_status = if remote_available {
        RemoteTraceExportStatus::Available
    } else {
        RemoteTraceExportStatus::Unavailable
    };
    let remote_trace_export_status_reason = (!remote_available).then(|| {
        "OTEL_EXPORTER_OTLP_ENDPOINT is not configured or remote trace link is pending".to_string()
    });
    let trace_correlation_ready = stored.trace_id.is_some() && stored.harness_job_id.is_some();
    let trace_correlation_status = if trace_correlation_ready {
        TraceCorrelationStatus::Available
    } else {
        TraceCorrelationStatus::Degraded
    };
    let trace_correlation_status_reason = (!trace_correlation_ready)
        .then(|| "adapter has not observed both trace_id and harness_job_id".to_string());

    TraceReviewStatus {
        trace_status,
        trace_status_reason,
        remote_trace_export_status,
        remote_trace_export_status_reason,
        trace_correlation_status,
        trace_correlation_status_reason,
        trace_id: stored.trace_id.clone(),
        traceparent: stored.traceparent.clone(),
        harness_job_id: stored.harness_job_id.clone(),
    }
}

/// Run timeline operation for the product API server.
fn run_timeline(
    run: &Run,
    logs: &[String],
    artifacts: &[Value],
    trace: &TraceReviewStatus,
) -> Vec<RunTimelineEvent> {
    let mut events = vec![RunTimelineEvent {
        event_type: "run_started".to_string(),
        label: "Run started".to_string(),
        occurred_at: Some(run.created_at.clone()),
        source: "server".to_string(),
        artifact_url: None,
        detail: Some(format!("run_id={} flow_id={}", run.id, run.flow_id)),
    }];

    events.extend(
        logs.iter()
            .filter(|line| review_relevant_log(line))
            .map(|line| RunTimelineEvent {
                event_type: "agent_event".to_string(),
                label: line.clone(),
                occurred_at: None,
                source: "agent_log".to_string(),
                artifact_url: None,
                detail: None,
            }),
    );
    events.extend(artifacts.iter().filter_map(timeline_event_from_artifact));
    events.push(RunTimelineEvent {
        event_type: "trace_status".to_string(),
        label: format!("Trace status: {:?}", trace.trace_status).to_ascii_lowercase(),
        occurred_at: run.finished_at.clone(),
        source: "adapter".to_string(),
        artifact_url: None,
        detail: trace.trace_status_reason.clone(),
    });
    events
}

/// Review relevant log operation for the product API server.
fn review_relevant_log(line: &str) -> bool {
    let normalized = line.to_ascii_lowercase();
    [
        "agent",
        "selected",
        "plan",
        "click",
        "navigate",
        "assert",
        "evidence",
        "screenshot",
        "failed",
        "blocked",
        "retry",
        "timeout",
        "verdict",
    ]
    .iter()
    .any(|needle| normalized.contains(needle))
}

/// Timeline event from artifact operation for the product API server.
fn timeline_event_from_artifact(artifact: &Value) -> Option<RunTimelineEvent> {
    let kind = artifact.get("kind")?.as_str()?;
    let name = artifact.get("name").and_then(Value::as_str).unwrap_or(kind);
    let url = artifact
        .get("url")
        .and_then(Value::as_str)
        .map(ToString::to_string);
    let label = match kind {
        "trace" => "Full runtime trace captured".to_string(),
        "playwright-trace" => "Playwright trace captured".to_string(),
        "screenshot" => format!("Screenshot captured: {name}"),
        "log" => "Agent log captured".to_string(),
        _ => return None,
    };
    Some(RunTimelineEvent {
        event_type: "evidence_capture".to_string(),
        label,
        occurred_at: None,
        source: "evidence_bundle".to_string(),
        artifact_url: url,
        detail: Some(kind.to_string()),
    })
}

/// Extract logs operation for the product API server.
fn extract_logs(value: &Value) -> Option<Vec<String>> {
    value.get("logs_tail")?.as_array().map(|items| {
        items
            .iter()
            .filter_map(Value::as_str)
            .map(ToString::to_string)
            .collect()
    })
}

/// Init db operation for the product API server.
fn init_db(db: &Connection) -> Result<(), ApiError> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS flows (
            id TEXT PRIMARY KEY,
            data TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS runs (
            id TEXT PRIMARY KEY,
            flow_id TEXT NOT NULL,
            data TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY(flow_id) REFERENCES flows(id)
        );",
    )?;
    Ok(())
}

/// Load flows operation for the product API server.
fn load_flows(db: &Connection) -> Result<Vec<Flow>, ApiError> {
    let mut statement = db.prepare("SELECT data FROM flows ORDER BY created_at DESC")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    rows.map(|row| Ok(serde_json::from_str(&row?)?)).collect()
}

/// Load flow operation for the product API server.
fn load_flow(db: &Connection, id: &str) -> Result<Option<Flow>, ApiError> {
    let data: Option<String> = db
        .query_row("SELECT data FROM flows WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .optional()?;
    data.map(|value| Ok(serde_json::from_str(&value)?))
        .transpose()
}

/// Save flow operation for the product API server.
fn save_flow(db: &Connection, flow: &Flow) -> Result<(), ApiError> {
    db.execute(
        "INSERT OR REPLACE INTO flows (id, data, created_at) VALUES (?1, ?2, ?3)",
        params![flow.id, serde_json::to_string(flow)?, flow.created_at],
    )?;
    Ok(())
}

/// Load runs operation for the product API server.
fn load_runs(db: &Connection) -> Result<Vec<StoredRun>, ApiError> {
    let mut statement = db.prepare("SELECT data FROM runs ORDER BY created_at DESC")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    rows.map(|row| Ok(serde_json::from_str(&row?)?)).collect()
}

/// Load run operation for the product API server.
fn load_run(db: &Connection, id: &str) -> Result<Option<StoredRun>, ApiError> {
    let data: Option<String> = db
        .query_row("SELECT data FROM runs WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .optional()?;
    data.map(|value| Ok(serde_json::from_str(&value)?))
        .transpose()
}

/// Save run operation for the product API server.
fn save_run(db: &Connection, run: &StoredRun) -> Result<(), ApiError> {
    db.execute(
        "INSERT OR REPLACE INTO runs (id, flow_id, data, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![
            run.run.id,
            run.run.flow_id,
            serde_json::to_string(run)?,
            run.run.created_at
        ],
    )?;
    Ok(())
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
