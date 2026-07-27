use std::{
    cmp::Ordering,
    fs,
    path::{Path, PathBuf},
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
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone)]
/// Settings data used by the product API server.
pub struct Settings {
    /// Bind addr value for this API data type.
    pub bind_addr: String,
    /// Database path value for this API data type.
    pub database_path: PathBuf,
    /// Artifacts dir value for this API data type.
    pub artifacts_dir: PathBuf,
    /// Manager base url value for this API data type.
    pub manager_base_url: String,
    /// `LangSmith` API key value for trace lookup.
    pub langsmith_api_key: Option<String>,
    /// `LangSmith` API url value for trace lookup.
    pub langsmith_api_url: String,
}

impl Settings {
    /// Builds API settings from environment variables.
    ///
    /// # Errors
    ///
    /// Returns an error if settings validation starts depending on fallible
    /// environment parsing in the future.
    pub fn from_env() -> Result<Self, ApiError> {
        Ok(Self {
            bind_addr: env_or("API_BIND_ADDR", "127.0.0.1:8787"),
            database_path: PathBuf::from(env_or("API_DATABASE_PATH", "data/api.sqlite3")),
            artifacts_dir: PathBuf::from(env_or("API_ARTIFACTS_DIR", "data/artifacts")),
            manager_base_url: env_or("API_MANAGER_BASE_URL", "http://127.0.0.1:5790")
                .trim_end_matches('/')
                .to_string(),
            langsmith_api_key: Some(require_langsmith_api_key(env_first(&[
                "LANGSMITH_PI_API_KEY",
                "LANGSMITH_API_KEY",
                "LANGCHAIN_API_KEY",
            ]))?),
            langsmith_api_url: langsmith_api_url(
                env_first(&[
                    "LANGSMITH_PI_ENDPOINT",
                    "LANGSMITH_ENDPOINT",
                    "LANGCHAIN_ENDPOINT",
                ])
                .as_deref(),
            ),
        })
    }
}

/// Env or operation for the product API server.
fn env_or(key: &str, fallback: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| fallback.to_string())
}

/// Env first operation for the product API server.
fn env_first(keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        std::env::var(key)
            .ok()
            .filter(|value| !value.trim().is_empty())
    })
}

/// Langsmith API url operation for the product API server.
fn langsmith_api_url(endpoint: Option<&str>) -> String {
    let base = endpoint
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("https://api.smith.langchain.com")
        .trim_end_matches('/');
    if base.ends_with("/api/v1") {
        base.to_string()
    } else {
        format!("{base}/api/v1")
    }
}

/// Requires a `LangSmith` API key for trace lookup.
fn require_langsmith_api_key(value: Option<String>) -> Result<String, ApiError> {
    value
        .filter(|api_key| !api_key.trim().is_empty())
        .ok_or_else(|| ApiError::Configuration("LANGSMITH_API_KEY is required".to_string()))
}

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

#[derive(Debug, Serialize, Deserialize)]
/// Health response data used by the product API server.
pub struct HealthResponse {
    /// Ok value for this API data type.
    ok: bool,
    /// Service value for this API data type.
    service: &'static str,
}

/// Health operation for the product API server.
pub(crate) async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        ok: true,
        service: "api",
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Flow data used by the product API server.
pub struct Flow {
    /// Id value for this API data type.
    id: String,
    /// Name value for this API data type.
    name: String,
    /// Target url value for this API data type.
    target_url: String,
    /// Goal value for this API data type.
    goal: String,
    /// Auth hint value for this API data type.
    auth_hint: Option<String>,
    /// Success hint value for this API data type.
    success_hint: Option<String>,
    #[serde(default)]
    /// Report template JSON that tells the agent which answers to return.
    report_template: Option<Value>,
    /// Created at value for this API data type.
    created_at: String,
}

#[derive(Debug, Deserialize)]
/// Create flow request data used by the product API server.
pub struct CreateFlowRequest {
    /// Name value for this API data type.
    name: Option<String>,
    /// Target url value for this API data type.
    target_url: String,
    /// Goal value for this API data type.
    goal: String,
    /// Auth hint value for this API data type.
    auth_hint: Option<String>,
    /// Success hint value for this API data type.
    success_hint: Option<String>,
    /// Report template JSON that tells the agent which answers to return.
    report_template: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Run data used by the product API server.
pub struct Run {
    /// Id value for this API data type.
    id: String,
    /// Flow id value for this API data type.
    flow_id: String,
    /// Status value for this API data type.
    status: RunStatus,
    /// Confidence value for this API data type.
    confidence: Option<f64>,
    /// Agent result score from 0.0 to 1.0.
    #[serde(default, deserialize_with = "deserialize_agent_result")]
    agent_result: Option<f64>,
    /// Agent summary value for this API data type.
    agent_summary: Option<String>,
    /// Report value for this API data type.
    report: Option<String>,
    #[serde(default)]
    /// Structured report answers returned by the runtime agent.
    report_answers: Option<Value>,
    /// Blocked bucket value for this API data type.
    blocked_bucket: Option<String>,
    /// Review decision value for this API data type.
    review_decision: Option<ReviewDecision>,
    /// Review note value for this API data type.
    review_note: Option<String>,
    /// Created at value for this API data type.
    created_at: String,
    /// Finished at value for this API data type.
    finished_at: Option<String>,
    /// Reviewed at value for this API data type.
    reviewed_at: Option<String>,
    /// Archived at value for this API data type.
    archived_at: Option<String>,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Run status states used by the product API server.
pub enum RunStatus {
    /// Initializing state for this API enum.
    Initializing,
    /// Running state for this API enum.
    Running,
    /// Done state for this API enum.
    Done,
    /// Blocked state for this API enum.
    Blocked,
    /// Stopped state for this API enum.
    Stopped,
    /// Failed state for this API enum.
    Failed,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Review decision states used by the product API server.
pub enum ReviewDecision {
    /// Pass state for this API enum.
    Pass,
    /// Exception state for this API enum.
    Exception,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Stored run data used by the product API server.
pub struct StoredRun {
    #[serde(flatten)]
    /// Run value for this API data type.
    run: Run,
    /// Manager current value for this API data type.
    manager_current: Option<Value>,
    /// Manager last result value for this API data type.
    manager_last_result: Option<Value>,
    /// Manager langsmith value for this API data type.
    manager_langsmith: Option<Value>,
    #[serde(default)]
    /// Adapter-owned trace identifier for the run.
    trace_id: Option<String>,
    #[serde(default)]
    /// W3C traceparent propagated from the adapter into the harness.
    traceparent: Option<String>,
    #[serde(default)]
    /// Harness job identifier correlated by the adapter.
    harness_job_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
/// Evidence data used by the product API server.
pub struct Evidence {
    /// Run value for this API data type.
    run: Run,
    /// Logs value for this API data type.
    logs: Vec<String>,
    /// Artifacts value for this API data type.
    artifacts: Vec<Value>,
    /// Artifact summary value for this API data type.
    artifact_summary: Vec<EvidenceArtifactSummary>,
    /// Review-oriented timeline derived from useful trace and fallback events.
    run_timeline: Vec<RunTimelineEvent>,
    /// Trace availability and correlation status for this run.
    trace: TraceReviewStatus,
    /// Canonical current-vs-baseline comparison for this run.
    comparison: RunComparison,
    /// Langsmith value for this API data type.
    langsmith: Option<Value>,
    /// Manager value for this API data type.
    manager: EvidenceManager,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Evidence artifact status data used by the product API server.
pub enum EvidenceArtifactStatus {
    /// Required evidence artifact is present.
    Ready,
    /// Required evidence artifact is not present.
    Missing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Evidence artifact summary data used by the product API server.
pub struct EvidenceArtifactSummary {
    /// Kind value for this API data type.
    kind: String,
    /// Label value for this API data type.
    label: String,
    /// Status value for this API data type.
    status: EvidenceArtifactStatus,
    /// Url value for this API data type.
    url: Option<String>,
    /// Reason value for this API data type.
    reason: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
/// Evidence manager data used by the product API server.
pub struct EvidenceManager {
    /// Current value for this API data type.
    current: Option<Value>,
    /// Last result value for this API data type.
    last_result: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Run timeline event data exposed to QA leads.
pub struct RunTimelineEvent {
    /// Event type value for this API data type.
    event_type: String,
    /// Label value for this API data type.
    label: String,
    /// Occurred at value for this API data type.
    occurred_at: Option<String>,
    /// Source value for this API data type.
    source: String,
    /// Artifact url value for this API data type.
    artifact_url: Option<String>,
    /// Detail value for this API data type.
    detail: Option<String>,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Local trace capture status states used by the product API server.
pub enum TraceStatus {
    /// Available state for this API enum.
    Available,
    /// Partial state for this API enum.
    Partial,
    /// Unavailable state for this API enum.
    Unavailable,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Remote trace export status states used by the product API server.
pub enum RemoteTraceExportStatus {
    /// Available state for this API enum.
    Available,
    /// Unavailable state for this API enum.
    Unavailable,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Trace correlation status states used by the product API server.
pub enum TraceCorrelationStatus {
    /// Available state for this API enum.
    Available,
    /// Degraded state for this API enum.
    Degraded,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Trace review status shown alongside the Evidence Bundle.
pub struct TraceReviewStatus {
    /// Local trace capture status value for this API data type.
    trace_status: TraceStatus,
    /// Local trace capture reason value for this API data type.
    trace_status_reason: Option<String>,
    /// Remote trace export status value for this API data type.
    remote_trace_export_status: RemoteTraceExportStatus,
    /// Remote trace export reason value for this API data type.
    remote_trace_export_status_reason: Option<String>,
    /// Trace correlation status value for this API data type.
    trace_correlation_status: TraceCorrelationStatus,
    /// Trace correlation reason value for this API data type.
    trace_correlation_status_reason: Option<String>,
    /// Trace id value for this API data type.
    trace_id: Option<String>,
    /// Traceparent value for this API data type.
    traceparent: Option<String>,
    /// Harness job id value for this API data type.
    harness_job_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Canonical comparison result for a current run and selected baseline.
pub struct RunComparison {
    /// Comparison verdict for release review.
    verdict: ComparisonVerdict,
    /// Current run id value for this API data type.
    current_run_id: String,
    /// Selected baseline run id, when available.
    baseline_run_id: Option<String>,
    /// Comparison key used for baseline selection.
    comparison_key: ComparisonKey,
    /// Baseline selection metadata.
    baseline_selection: BaselineSelection,
    /// Baseline run summary, when available.
    baseline_run: Option<ComparisonRunSummary>,
    /// Current run summary.
    current_run: ComparisonRunSummary,
    /// Meaningful changes that may affect release confidence.
    meaningful_changes: Vec<MeaningfulChange>,
    /// Evidence links for current and baseline run outputs.
    evidence_links: Vec<ComparisonEvidenceLink>,
    /// Recommended reviewer action.
    recommended_action: RecommendedAction,
    /// Completeness status for this comparison.
    comparison_status: ComparisonStatus,
    /// Reason for partial, degraded, or inconclusive status.
    reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Comparison verdict states used by the product API server.
pub enum ComparisonVerdict {
    /// Current run improved over baseline.
    Improved,
    /// Current run regressed against baseline.
    Regressed,
    /// Current run is meaningfully unchanged.
    Unchanged,
    /// Comparison cannot produce a confident verdict.
    Inconclusive,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Comparison completeness states used by the product API server.
pub enum ComparisonStatus {
    /// Comparison has enough evidence and compatible inputs.
    Complete,
    /// Comparison is valid but some inputs changed.
    Partial,
    /// Comparison is valid but evidence is missing.
    Degraded,
    /// Comparison cannot be made confidently.
    Inconclusive,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
/// Reviewer action recommended by the canonical comparison.
pub enum RecommendedAction {
    /// No reviewer action is needed.
    NoAction,
    /// Reviewer should investigate changed evidence.
    Investigate,
    /// Reviewer should rerun before deciding.
    Rerun,
    /// Reviewer should block release.
    BlockRelease,
    /// Reviewer should manually review comparison context.
    ManualReview,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Stable identity fields used to select compatible baselines.
pub struct ComparisonKey {
    /// Flow id value for this API data type.
    flow_id: String,
    /// Flow version value for this API data type.
    flow_version: String,
    /// Environment key value for this API data type.
    environment_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Baseline selection metadata used by comparison surfaces.
pub struct BaselineSelection {
    /// Selection strategy value for this API data type.
    strategy: String,
    /// Selected completed timestamp, when a baseline exists.
    selected_completed_at: Option<String>,
    /// Reason value for this API data type.
    reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Compact run summary used by comparison surfaces.
pub struct ComparisonRunSummary {
    /// Run id value for this API data type.
    run_id: String,
    /// Status value for this API data type.
    status: RunStatus,
    /// Verdict score value for this API data type.
    agent_result: Option<f64>,
    /// Target or environment label for this run.
    environment_key: String,
    /// Completed at value for this API data type.
    completed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Meaningful comparison change used by release review.
pub struct MeaningfulChange {
    /// Change type value for this API data type.
    change_type: String,
    /// Human-readable label for this change.
    label: String,
    /// Baseline value summary.
    baseline: Option<String>,
    /// Current value summary.
    current: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Evidence link used by the comparison panel.
pub struct ComparisonEvidenceLink {
    /// Link label value for this API data type.
    label: String,
    /// Current run evidence URL.
    current_url: Option<String>,
    /// Baseline run evidence URL.
    baseline_url: Option<String>,
}

#[derive(Debug, Deserialize)]
/// Review request data used by the product API server.
pub struct ReviewRequest {
    /// Decision value for this API data type.
    decision: ReviewDecision,
    /// Note value for this API data type.
    note: Option<String>,
}

#[derive(Debug, Deserialize)]
/// Stop request data used by the product API server.
pub struct StopRequest {}

/// List flows operation for the product API server.
pub(crate) async fn list_flows(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Flow>>, ApiError> {
    let db = state.lock_db()?;
    Ok(Json(load_flows(&db)?))
}

/// Create flow operation for the product API server.
pub(crate) async fn create_flow(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateFlowRequest>,
) -> Result<Json<Flow>, ApiError> {
    if request.target_url.trim().is_empty() {
        return Err(ApiError::BadRequest("target_url is required".to_string()));
    }
    if request.goal.trim().is_empty() {
        return Err(ApiError::BadRequest("goal is required".to_string()));
    }
    if !request
        .report_template
        .as_ref()
        .is_none_or(Value::is_object)
    {
        return Err(ApiError::BadRequest(
            "report_template must be a JSON object".to_string(),
        ));
    }

    let flow = Flow {
        id: Uuid::new_v4().to_string(),
        name: request
            .name
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| truncate(&request.goal, 40)),
        target_url: request.target_url,
        goal: request.goal,
        auth_hint: empty_to_none(request.auth_hint),
        success_hint: empty_to_none(request.success_hint),
        report_template: request.report_template,
        created_at: now_iso(),
    };

    let db = state.lock_db()?;
    save_flow(&db, &flow)?;
    Ok(Json(flow))
}

/// List runs operation for the product API server.
pub(crate) async fn list_runs(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Run>>, ApiError> {
    if let Err(err) = refresh_running_run(&state).await {
        eprintln!("failed to refresh running run: {err}");
    }
    let db = state.lock_db()?;
    Ok(Json(
        load_runs(&db)?.into_iter().map(|item| item.run).collect(),
    ))
}

/// Start run operation for the product API server.
pub(crate) async fn start_run(
    State(state): State<Arc<AppState>>,
    AxumPath(flow_id): AxumPath<String>,
) -> Result<Json<Run>, ApiError> {
    let flow = {
        let db = state.lock_db()?;
        load_flow(&db, &flow_id)?.ok_or(ApiError::NotFound)?
    };

    let mut stored = StoredRun {
        run: Run {
            id: Uuid::new_v4().to_string(),
            flow_id: flow.id.clone(),
            status: RunStatus::Running,
            confidence: None,
            agent_result: None,
            agent_summary: None,
            report: None,
            report_answers: None,
            blocked_bucket: None,
            review_decision: None,
            review_note: None,
            created_at: now_iso(),
            finished_at: None,
            reviewed_at: None,
            archived_at: None,
        },
        manager_current: None,
        manager_last_result: None,
        manager_langsmith: None,
        trace_id: None,
        traceparent: None,
        harness_job_id: None,
    };
    stored.trace_id = Some(adapter_trace_id(&stored.run.id));
    stored.traceparent = Some(adapter_traceparent(&stored.run.id));

    {
        let db = state.lock_db()?;
        save_run(&db, &stored)?;
    };

    let run_prefix = stored.run.id.chars().take(8).collect::<String>();
    let langsmith_metadata = serde_json::json!({
        "startup_run_id": stored.run.id,
        "startup_flow_id": flow.id,
        "startup_trace_id": stored.trace_id,
    });
    let trace_context = adapter_trace_context(&flow, &stored.run);
    let manager_start = serde_json::json!({
        "name": format!("startup-run-{run_prefix}"),
        "env": {
            "BRIDGE_STARTUP_TASK_JSON": serde_json::to_string(&startup_task(&flow, &stored.run))?,
            "BRIDGE_TRACE_CONTEXT_JSON": trace_context.to_string(),
            "OTEL_TRACE_CONTEXT": trace_context.to_string(),
            "LANGSMITH_METADATA": langsmith_metadata.to_string(),
            "LANGSMITH_PI_METADATA": langsmith_metadata.to_string()
        }
    });

    match state
        .client
        .post(format!("{}/start", state.settings.manager_base_url))
        .json(&manager_start)
        .send()
        .await
    {
        Ok(response) if response.status().is_success() => {
            let body: Value = response.json().await?;
            stored.manager_current = body.get("current").cloned();
            let status = status_from_current(stored.manager_current.as_ref());
            merge_from_manager(&mut stored, &status);
        }
        Ok(response) => {
            stored.run.status = RunStatus::Failed;
            stored.run.report = Some(format!("manager start failed: HTTP {}", response.status()));
            stored.run.finished_at = Some(now_iso());
        }
        Err(error) => {
            stored.run.status = RunStatus::Failed;
            stored.run.report = Some(format!("manager start failed: {error}"));
            stored.run.finished_at = Some(now_iso());
        }
    }

    let db = state.lock_db()?;
    save_run(&db, &stored)?;
    Ok(Json(stored.run))
}

/// Get evidence operation for the product API server.
pub(crate) async fn get_evidence(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
) -> Result<Json<Evidence>, ApiError> {
    if let Err(err) = refresh_running_run(&state).await {
        eprintln!("failed to refresh running run: {err}");
    }
    let (stored, all_runs) = {
        let db = state.lock_db()?;
        let stored = load_run(&db, &run_id)?.ok_or(ApiError::NotFound)?;
        let all_runs = load_runs(&db)?;
        (stored, all_runs)
    };

    let logs = stored
        .manager_current
        .as_ref()
        .and_then(extract_logs)
        .or_else(|| {
            stored
                .manager_last_result
                .as_ref()
                .and_then(|value| extract_logs(value.get("container")?))
        })
        .unwrap_or_default();
    let artifacts = extract_artifacts(
        stored.manager_current.as_ref(),
        stored.manager_last_result.as_ref(),
    );
    let artifact_summary = artifact_summary(
        &artifacts,
        stored
            .manager_last_result
            .as_ref()
            .and_then(runtime_failure),
    );

    let langsmith = enrich_langsmith_trace_url(&state, stored.manager_langsmith.clone(), &stored.run.id).await;
    let trace = trace_review_status(&stored, &artifacts, langsmith.as_ref());
    let run_timeline = run_timeline(&stored.run, &logs, &artifacts, &trace);
    let comparison = run_comparison(&stored, &all_runs);
    let run = stored.run;

    Ok(Json(Evidence {
        run,
        logs,
        artifacts,
        artifact_summary,
        run_timeline,
        trace,
        comparison,
        langsmith,
        manager: EvidenceManager {
            current: stored.manager_current,
            last_result: stored.manager_last_result,
        },
    }))
}

/// Enrich langsmith trace url operation for the product API server.
async fn enrich_langsmith_trace_url(
    state: &AppState,
    langsmith: Option<Value>,
    run_id: &str,
) -> Option<Value> {
    let mut langsmith = langsmith?;
    let has_trace_url = langsmith
        .get("url")
        .and_then(Value::as_str)
        .is_some_and(is_langsmith_trace_url);
    if has_trace_url {
        return Some(langsmith);
    }

    let project = langsmith.get("project")?.as_str()?;
    let Some(app_path) = fetch_langsmith_trace_app_path(state, project, run_id)
        .await
        .ok()
        .flatten()
    else {
        return Some(langsmith);
    };
    let base_url = langsmith
        .get("url")
        .and_then(Value::as_str)
        .filter(|url| !url.trim().is_empty())
        .unwrap_or("https://smith.langchain.com/");
    langsmith["url"] = Value::String(langsmith_app_url(base_url, &app_path));
    Some(langsmith)
}

/// Fetch langsmith trace app path operation for the product API server.
async fn fetch_langsmith_trace_app_path(
    state: &AppState,
    project: &str,
    run_id: &str,
) -> Result<Option<String>, reqwest::Error> {
    let Some(api_key) = &state.settings.langsmith_api_key else {
        return Ok(None);
    };
    let session_url = format!("{}/sessions", state.settings.langsmith_api_url);
    let sessions: Value = state
        .client
        .get(session_url)
        .query(&[("name", project)])
        .header("x-api-key", api_key)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let Some(session_id) = sessions
        .as_array()
        .and_then(|items| items.first())
        .and_then(|item| item.get("id"))
        .and_then(Value::as_str)
    else {
        return Ok(None);
    };

    let runs_url = format!("{}/runs/query", state.settings.langsmith_api_url);
    let body = serde_json::json!({
        "session": [session_id],
        "is_root": true,
        "select": ["app_path", "id", "trace_id", "start_time", "extra"],
        "limit": 20,
        "order": "desc"
    });
    let runs: Value = state
        .client
        .post(runs_url)
        .header("x-api-key", api_key)
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(runs
        .as_array()
        .or_else(|| runs.get("runs").and_then(Value::as_array))
        .and_then(|items| {
            items.iter().find(|item| {
                item.get("extra")
                    .and_then(|extra| extra.get("metadata"))
                    .and_then(|metadata| metadata.get("startup_run_id"))
                    .and_then(Value::as_str)
                    == Some(run_id)
            })
        })
        .and_then(|item| item.get("app_path"))
        .and_then(Value::as_str)
        .map(ToString::to_string))
}

/// Langsmith app url operation for the product API server.
fn langsmith_app_url(base_url: &str, app_path: &str) -> String {
    if app_path.starts_with("http://") || app_path.starts_with("https://") {
        return app_path.to_string();
    }
    format!(
        "{}/{}",
        base_url.trim_end_matches('/'),
        app_path.trim_start_matches('/')
    )
}

/// Is langsmith trace url operation for the product API server.
fn is_langsmith_trace_url(url: &str) -> bool {
    url.contains("/r/") || url.contains("/traces/")
}

/// Stop run operation for the product API server.
pub(crate) async fn stop_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    Json(_request): Json<StopRequest>,
) -> Result<Json<Run>, ApiError> {
    let mut stored = {
        let db = state.lock_db()?;
        load_run(&db, &run_id)?.ok_or(ApiError::NotFound)?
    };

    match state
        .client
        .post(format!("{}/stop", state.settings.manager_base_url))
        .json(&serde_json::json!({}))
        .send()
        .await
    {
        Ok(response) if response.status().is_success() => {
            let body: Value = response.json().await?;
            let result = body.get("result").cloned();
            stored.manager_current = None;
            stored.manager_last_result = result;
            stored.run.status = RunStatus::Stopped;
            stored.run.finished_at.get_or_insert_with(now_iso);
        }
        Ok(response) => {
            stored.run.status = RunStatus::Stopped;
            stored.run.report = Some(format!("manager stop failed: HTTP {}", response.status()));
            stored.run.finished_at.get_or_insert_with(now_iso);
        }
        Err(error) => {
            stored.run.status = RunStatus::Stopped;
            stored.run.report = Some(format!("manager stop failed: {error}"));
            stored.run.finished_at.get_or_insert_with(now_iso);
        }
    }

    let db = state.lock_db()?;
    save_run(&db, &stored)?;
    Ok(Json(stored.run))
}

/// Review run operation for the product API server.
pub(crate) async fn review_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    Json(request): Json<ReviewRequest>,
) -> Result<Json<Run>, ApiError> {
    let mut stored = {
        let db = state.lock_db()?;
        load_run(&db, &run_id)?.ok_or(ApiError::NotFound)?
    };
    stored.run.review_decision = Some(request.decision);
    stored.run.review_note = empty_to_none(request.note);
    stored.run.reviewed_at = Some(now_iso());

    let db = state.lock_db()?;
    save_run(&db, &stored)?;
    Ok(Json(stored.run))
}

/// Archive run operation for the product API server.
pub(crate) async fn archive_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
) -> Result<Json<Run>, ApiError> {
    let mut stored = {
        let db = state.lock_db()?;
        load_run(&db, &run_id)?.ok_or(ApiError::NotFound)?
    };
    stored.run.archived_at.get_or_insert_with(now_iso);

    let db = state.lock_db()?;
    save_run(&db, &stored)?;
    Ok(Json(stored.run))
}

/// Unarchive run operation for the product API server.
pub(crate) async fn unarchive_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
) -> Result<Json<Run>, ApiError> {
    let mut stored = {
        let db = state.lock_db()?;
        load_run(&db, &run_id)?.ok_or(ApiError::NotFound)?
    };
    stored.run.archived_at = None;

    let db = state.lock_db()?;
    save_run(&db, &stored)?;
    Ok(Json(stored.run))
}

/// Artifact operation for the product API server.
pub(crate) async fn artifact(
    State(state): State<Arc<AppState>>,
    AxumPath(path): AxumPath<String>,
) -> Result<Response, ApiError> {
    let relative = PathBuf::from(path);
    if relative
        .components()
        .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err(ApiError::BadRequest(
            "artifact path cannot contain ..".to_string(),
        ));
    }
    let full_path = state.settings.artifacts_dir.join(relative);
    if !full_path.is_file() {
        return Err(ApiError::NotFound);
    }
    let bytes = tokio::fs::read(&full_path).await?;
    let mut headers = HeaderMap::new();
    if let Some(content_type) = content_type_for(&full_path) {
        headers.insert(
            header::CONTENT_TYPE,
            content_type.parse().expect("valid content type"),
        );
    }
    Ok((headers, Body::from(bytes)).into_response())
}

/// Refresh running run operation for the product API server.
async fn refresh_running_run(state: &Arc<AppState>) -> Result<(), ApiError> {
    let running = {
        let db = state.lock_db()?;
        load_runs(&db)?.into_iter().find(|item| {
            matches!(
                item.run.status,
                RunStatus::Running | RunStatus::Initializing
            )
        })
    };
    let Some(mut stored) = running else {
        return Ok(());
    };

    let response = state
        .client
        .get(format!("{}/status", state.settings.manager_base_url))
        .send()
        .await?;
    if !response.status().is_success() {
        return Ok(());
    }
    let status: Value = response.json().await?;
    merge_from_manager(&mut stored, &status);

    let db = state.lock_db()?;
    save_run(&db, &stored)?;
    Ok(())
}

/// Merge from manager operation for the product API server.
fn merge_from_manager(stored: &mut StoredRun, status: &Value) {
    let current = status
        .get("current")
        .cloned()
        .filter(|value| !value.is_null());
    let last_result = status
        .get("last_result")
        .cloned()
        .filter(|value| !value.is_null())
        .or_else(|| stored.manager_last_result.clone());
    let source = current.clone().or_else(|| {
        last_result
            .as_ref()
            .and_then(|value| value.get("container").cloned())
    });

    if let Some(agent_report) = status.get("agent_report").filter(|value| !value.is_null()) {
        stored.run.agent_result = agent_report_score(agent_report).or(stored.run.agent_result);
        stored.run.agent_summary = agent_report
            .get("summary")
            .and_then(Value::as_str)
            .map(ToString::to_string)
            .or_else(|| stored.run.agent_summary.clone());
        stored.run.report_answers = agent_report
            .get("answers")
            .cloned()
            .filter(|value| !value.is_null())
            .or_else(|| stored.run.report_answers.clone());
    }

    stored.manager_current = current;
    stored.manager_last_result = if stored.manager_current.is_some() {
        None
    } else {
        last_result
    };
    stored.manager_langsmith = status
        .get("langsmith")
        .cloned()
        .filter(|value| !value.is_null())
        .or_else(|| stored.manager_langsmith.clone());
    stored.harness_job_id = source
        .as_ref()
        .and_then(harness_job_id)
        .or_else(|| stored.harness_job_id.clone());
    stored.run.report = describe_report(
        stored.manager_current.as_ref(),
        stored.manager_last_result.as_ref(),
    )
    .or_else(|| stored.run.report.clone());
    stored.run.status = infer_run_status(
        source.as_ref(),
        stored.manager_last_result.as_ref(),
        stored.run.agent_result,
    );
    if !matches!(
        stored.run.status,
        RunStatus::Running | RunStatus::Initializing
    ) && stored.run.finished_at.is_none()
    {
        stored.run.finished_at = Some(now_iso());
    }
}

/// Harness job id operation for the product API server.
fn harness_job_id(source: &Value) -> Option<String> {
    source
        .get("container_id")
        .or_else(|| source.get("name"))
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(ToString::to_string)
}

/// Infer run status operation for the product API server.
fn infer_run_status(
    source: Option<&Value>,
    result: Option<&Value>,
    agent_result: Option<f64>,
) -> RunStatus {
    if source
        .and_then(|value| value.get("running"))
        .and_then(Value::as_bool)
        == Some(true)
    {
        return RunStatus::Running;
    }
    if result
        .and_then(|value| value.get("final_reason"))
        .and_then(Value::as_str)
        == Some("stopped")
    {
        return RunStatus::Stopped;
    }
    if result.and_then(runtime_failure).is_some() {
        return RunStatus::Failed;
    }
    if let Some(agent_result) = agent_result {
        if agent_result <= 0.0 {
            return RunStatus::Failed;
        }
        return RunStatus::Done;
    }
    if let Some(exit_code) = source
        .and_then(|value| value.get("exit_code"))
        .and_then(Value::as_i64)
    {
        return if exit_code == 0 {
            RunStatus::Done
        } else {
            RunStatus::Failed
        };
    }
    if source.is_none() {
        RunStatus::Initializing
    } else {
        RunStatus::Done
    }
}

/// Status from current operation for the product API server.
fn status_from_current(current: Option<&Value>) -> Value {
    serde_json::json!({ "ok": true, "current": current, "last_result": null, "agent_report": null, "langsmith": null })
}

/// Agent report score operation for the product API server.
fn agent_report_score(agent_report: &Value) -> Option<f64> {
    agent_report
        .get("score")
        .and_then(Value::as_f64)
        .filter(|score| (0.0..=1.0).contains(score) && score.is_finite())
        .or_else(|| legacy_agent_status_score(agent_report))
}

/// Legacy agent status score operation for the product API server.
fn legacy_agent_status_score(agent_report: &Value) -> Option<f64> {
    match agent_report.get("status").and_then(Value::as_str) {
        Some("pass") => Some(1.0),
        Some("failed") => Some(0.0),
        _ => None,
    }
}

/// Deserialize agent result operation for the product API server.
fn deserialize_agent_result<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(value.and_then(|value| match value {
        Value::Number(number) => number
            .as_f64()
            .filter(|score| (0.0..=1.0).contains(score) && score.is_finite()),
        Value::String(status) if status == "pass" => Some(1.0),
        Value::String(status) if status == "failed" => Some(0.0),
        _ => None,
    }))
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
    serde_json::json!({
        "prompt": flow.goal,
        "target_url": flow.target_url,
        "auth_hint": flow.auth_hint,
        "success_hint": flow.success_hint,
        "report_template": flow.report_template,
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
        .filter(|character| character.is_ascii_digit() || matches!(character, 'a'..='f' | 'A'..='F'))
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
        TraceStatus::Unavailable => Some("local full-trace.jsonl artifact is unavailable".to_string()),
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
    let remote_trace_export_status_reason = (!remote_available)
        .then(|| "OTEL_EXPORTER_OTLP_ENDPOINT is not configured or remote trace link is pending".to_string());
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

    events.extend(logs.iter().filter(|line| review_relevant_log(line)).map(|line| {
        RunTimelineEvent {
            event_type: "agent_event".to_string(),
            label: line.clone(),
            occurred_at: None,
            source: "agent_log".to_string(),
            artifact_url: None,
            detail: None,
        }
    }));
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

/// Run comparison operation for the product API server.
fn run_comparison(current: &StoredRun, all_runs: &[StoredRun]) -> RunComparison {
    let comparison_key = comparison_key(current);
    let baseline = all_runs
        .iter()
        .filter(|candidate| compatible_baseline(current, candidate, &comparison_key))
        .max_by_key(|candidate| candidate.run.finished_at.as_deref().unwrap_or(""));
    let Some(baseline) = baseline else {
        return inconclusive_comparison(current, comparison_key, "no_compatible_baseline");
    };
    let mut meaningful_changes = meaningful_changes(&baseline.run, &current.run);
    let report_questions_changed = report_question_keys(baseline.run.report_answers.as_ref())
        != report_question_keys(current.run.report_answers.as_ref());
    if report_questions_changed
        && !meaningful_changes
            .iter()
            .any(|change| change.change_type == "report_answers")
    {
        meaningful_changes.push(MeaningfulChange {
            change_type: "report_answers".to_string(),
            label: "Report questions changed".to_string(),
            baseline: report_question_keys(baseline.run.report_answers.as_ref()).map(|keys| keys.join(", ")),
            current: report_question_keys(current.run.report_answers.as_ref()).map(|keys| keys.join(", ")),
        });
    }
    let verdict = comparison_verdict(&baseline.run, &current.run);
    let comparison_status = if report_questions_changed {
        ComparisonStatus::Partial
    } else if missing_evidence(current) || missing_evidence(baseline) {
        ComparisonStatus::Degraded
    } else {
        ComparisonStatus::Complete
    };
    let reason = match comparison_status {
        ComparisonStatus::Partial => Some("report_questions_changed".to_string()),
        ComparisonStatus::Degraded => Some("evidence_missing".to_string()),
        ComparisonStatus::Complete | ComparisonStatus::Inconclusive => None,
    };
    let recommended_action = recommended_action(&verdict, &comparison_status);
    RunComparison {
        verdict,
        current_run_id: current.run.id.clone(),
        baseline_run_id: Some(baseline.run.id.clone()),
        comparison_key,
        baseline_selection: BaselineSelection {
            strategy: "latest_completed_prior_same_comparison_key".to_string(),
            selected_completed_at: baseline.run.finished_at.clone(),
            reason: None,
        },
        baseline_run: Some(comparison_run_summary(baseline)),
        current_run: comparison_run_summary(current),
        meaningful_changes,
        evidence_links: evidence_links(current, Some(baseline)),
        recommended_action,
        comparison_status,
        reason,
    }
}

/// Inconclusive comparison operation for the product API server.
fn inconclusive_comparison(
    current: &StoredRun,
    comparison_key: ComparisonKey,
    reason: &str,
) -> RunComparison {
    RunComparison {
        verdict: ComparisonVerdict::Inconclusive,
        current_run_id: current.run.id.clone(),
        baseline_run_id: None,
        comparison_key,
        baseline_selection: BaselineSelection {
            strategy: "latest_completed_prior_same_comparison_key".to_string(),
            selected_completed_at: None,
            reason: Some(reason.to_string()),
        },
        baseline_run: None,
        current_run: comparison_run_summary(current),
        meaningful_changes: Vec::new(),
        evidence_links: evidence_links(current, None),
        recommended_action: RecommendedAction::ManualReview,
        comparison_status: ComparisonStatus::Inconclusive,
        reason: Some(reason.to_string()),
    }
}

/// Compatible baseline operation for the product API server.
fn compatible_baseline(
    current: &StoredRun,
    candidate: &StoredRun,
    comparison_key: &ComparisonKey,
) -> bool {
    candidate.run.id != current.run.id
        && candidate.run.finished_at.is_some()
        && current.run.finished_at.is_some()
        && candidate.run.finished_at < current.run.finished_at
        && matches!(
            candidate.run.status,
            RunStatus::Done | RunStatus::Failed | RunStatus::Blocked | RunStatus::Stopped
        )
        && comparison_key_matches(candidate, comparison_key)
}

/// Comparison key operation for the product API server.
fn comparison_key(stored: &StoredRun) -> ComparisonKey {
    ComparisonKey {
        flow_id: stored.run.flow_id.clone(),
        flow_version: report_question_keys(stored.run.report_answers.as_ref())
            .map(|keys| keys.join("|"))
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "unversioned".to_string()),
        environment_key: "default".to_string(),
    }
}

/// Comparison key matches operation for the product API server.
fn comparison_key_matches(stored: &StoredRun, key: &ComparisonKey) -> bool {
    let candidate_key = comparison_key(stored);
    candidate_key.flow_id == key.flow_id && candidate_key.environment_key == key.environment_key
}

/// Comparison run summary operation for the product API server.
fn comparison_run_summary(stored: &StoredRun) -> ComparisonRunSummary {
    ComparisonRunSummary {
        run_id: stored.run.id.clone(),
        status: stored.run.status,
        agent_result: stored.run.agent_result,
        environment_key: comparison_key(stored).environment_key,
        completed_at: stored.run.finished_at.clone(),
    }
}

/// Comparison verdict operation for the product API server.
fn comparison_verdict(baseline: &Run, current: &Run) -> ComparisonVerdict {
    if current.status == RunStatus::Done && baseline.status != RunStatus::Done {
        return ComparisonVerdict::Improved;
    }
    if current.status != RunStatus::Done && baseline.status == RunStatus::Done {
        return ComparisonVerdict::Regressed;
    }
    match (baseline.agent_result, current.agent_result) {
        (Some(base), Some(now)) => match now.partial_cmp(&base) {
            Some(Ordering::Greater) => ComparisonVerdict::Improved,
            Some(Ordering::Less) => ComparisonVerdict::Regressed,
            Some(Ordering::Equal) | None => ComparisonVerdict::Unchanged,
        },
        _ => ComparisonVerdict::Inconclusive,
    }
}

/// Meaningful changes operation for the product API server.
fn meaningful_changes(baseline: &Run, current: &Run) -> Vec<MeaningfulChange> {
    let mut changes = Vec::new();
    if baseline.status != current.status {
        changes.push(MeaningfulChange {
            change_type: "status".to_string(),
            label: "Run status changed".to_string(),
            baseline: Some(format!("{:?}", baseline.status).to_ascii_lowercase()),
            current: Some(format!("{:?}", current.status).to_ascii_lowercase()),
        });
    }
    if baseline.agent_result != current.agent_result {
        changes.push(MeaningfulChange {
            change_type: "agent_result".to_string(),
            label: "Agent score changed".to_string(),
            baseline: baseline.agent_result.map(|value| format!("{value:.2}")),
            current: current.agent_result.map(|value| format!("{value:.2}")),
        });
    }
    if baseline.report_answers != current.report_answers {
        changes.push(MeaningfulChange {
            change_type: "report_answers".to_string(),
            label: "Report answers changed".to_string(),
            baseline: report_question_keys(baseline.report_answers.as_ref()).map(|keys| keys.join(", ")),
            current: report_question_keys(current.report_answers.as_ref()).map(|keys| keys.join(", ")),
        });
    }
    changes
}

/// Report question keys operation for the product API server.
fn report_question_keys(answers: Option<&Value>) -> Option<Vec<String>> {
    let mut keys = answers?
        .as_object()?
        .keys()
        .cloned()
        .collect::<Vec<_>>();
    keys.sort();
    Some(keys)
}

/// Missing evidence operation for the product API server.
const fn missing_evidence(stored: &StoredRun) -> bool {
    stored.manager_last_result.is_none() && stored.manager_current.is_none()
}

/// Recommended action operation for the product API server.
const fn recommended_action(
    verdict: &ComparisonVerdict,
    status: &ComparisonStatus,
) -> RecommendedAction {
    match (verdict, status) {
        (_, ComparisonStatus::Inconclusive) => RecommendedAction::ManualReview,
        (_, ComparisonStatus::Degraded | ComparisonStatus::Partial) => RecommendedAction::Investigate,
        (ComparisonVerdict::Regressed, _) => RecommendedAction::BlockRelease,
        (ComparisonVerdict::Improved | ComparisonVerdict::Unchanged, _) => RecommendedAction::NoAction,
        (ComparisonVerdict::Inconclusive, _) => RecommendedAction::ManualReview,
    }
}

/// Evidence links operation for the product API server.
fn evidence_links(
    current: &StoredRun,
    baseline: Option<&StoredRun>,
) -> Vec<ComparisonEvidenceLink> {
    vec![ComparisonEvidenceLink {
        label: "Evidence Bundle".to_string(),
        current_url: Some(format!("/api/runs/{}/evidence", current.run.id)),
        baseline_url: baseline.map(|stored| format!("/api/runs/{}/evidence", stored.run.id)),
    }]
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

/// Content type for operation for the product API server.
fn content_type_for(path: &Path) -> Option<&'static str> {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("html") => Some("text/html; charset=utf-8"),
        Some("json") => Some("application/json"),
        Some("jsonl") => Some("application/x-ndjson"),
        Some("zip") => Some("application/zip"),
        Some("log" | "txt") => Some("text/plain; charset=utf-8"),
        Some("png") => Some("image/png"),
        Some("jpg" | "jpeg") => Some("image/jpeg"),
        Some("webm") => Some("video/webm"),
        _ => None,
    }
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
mod tests {
    use super::*;

    #[test]
    fn infer_status_prefers_running_snapshot() {
        let snapshot = serde_json::json!({ "running": true });
        assert_eq!(
            infer_run_status(Some(&snapshot), None, None),
            RunStatus::Running
        );
    }

    #[test]
    fn infer_status_uses_agent_report_after_exit() {
        let snapshot = serde_json::json!({ "running": false, "exit_code": 0 });
        assert_eq!(
            infer_run_status(Some(&snapshot), None, Some(0.0)),
            RunStatus::Failed
        );
    }

    #[test]
    fn infer_status_treats_positive_agent_score_as_done() {
        let snapshot = serde_json::json!({ "running": false, "exit_code": 0 });
        assert_eq!(
            infer_run_status(Some(&snapshot), None, Some(0.75)),
            RunStatus::Done
        );
    }

    #[test]
    fn agent_report_score_accepts_new_score_and_legacy_status() {
        assert_eq!(
            agent_report_score(&serde_json::json!({ "score": 0.42 })),
            Some(0.42)
        );
        assert_eq!(
            agent_report_score(&serde_json::json!({ "status": "pass" })),
            Some(1.0)
        );
        assert_eq!(
            agent_report_score(&serde_json::json!({ "status": "failed" })),
            Some(0.0)
        );
    }

    #[test]
    fn infer_status_treats_runtime_failure_as_failed_even_with_zero_exit() {
        let snapshot = serde_json::json!({ "running": false, "exit_code": 0 });
        let result = serde_json::json!({
            "final_reason": "agent_failed",
            "failure": { "category": "provider_auth", "reason": "OpenAI auth failed: invalid_api_key" },
            "container": snapshot
        });

        assert_eq!(
            infer_run_status(result.get("container"), Some(&result), None),
            RunStatus::Failed
        );
    }

    #[test]
    fn describe_report_includes_runtime_failure_and_trace_absence_reason() {
        let result = serde_json::json!({
            "final_reason": "agent_failed",
            "failure": {
                "category": "provider_auth",
                "reason": "OpenAI auth failed: invalid_api_key",
                "browser_trace_reason": "No Playwright trace was produced because browser tracing tools never ran.",
                "evidence": "OpenAI API error (401): Incorrect API key provided: [redacted] invalid_api_key"
            },
            "container": { "name": "startup-run-1", "image": "agent", "status": "exited", "running": false, "exit_code": 0, "command_line": "agent" }
        });

        let report = describe_report(None, Some(&result)).expect("report should be described");

        assert!(report.contains("failure: OpenAI auth failed: invalid_api_key"));
        assert!(report.contains("No Playwright trace was produced"));
        assert!(!report.contains("sk-"));
    }

    #[test]
    fn artifact_path_rejects_parent_dir() {
        let path = PathBuf::from("../secret");
        assert!(path
            .components()
            .any(|component| matches!(component, std::path::Component::ParentDir)));
    }

    #[test]
    fn langsmith_api_url_uses_versioned_api_base() {
        assert_eq!(
            langsmith_api_url(None),
            "https://api.smith.langchain.com/api/v1"
        );
        assert_eq!(
            langsmith_api_url(Some("https://api.smith.langchain.com/")),
            "https://api.smith.langchain.com/api/v1"
        );
        assert_eq!(
            langsmith_api_url(Some("https://api.smith.langchain.com/api/v1")),
            "https://api.smith.langchain.com/api/v1"
        );
    }

    #[test]
    fn require_langsmith_api_key_errors_when_missing() {
        let result = require_langsmith_api_key(None);

        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("LANGSMITH_API_KEY is required"));
    }

    #[test]
    fn evidence_artifacts_come_from_manager_snapshot() {
        let current = serde_json::json!({
            "artifacts": [
                { "kind": "playwright-trace", "name": "playwright-trace", "url": "/artifacts/run/playwright/trace.zip" }
            ]
        });

        let artifacts = extract_artifacts(Some(&current), None);

        assert_eq!(artifacts.len(), 1);
        assert_eq!(artifacts[0]["kind"], "playwright-trace");
        assert_eq!(artifacts[0]["url"], "/artifacts/run/playwright/trace.zip");
    }

    #[test]
    fn artifact_summary_marks_default_artifacts_ready() {
        let artifacts = vec![
            serde_json::json!({ "kind": "trace", "name": "full-trace", "url": "/artifacts/run/full-trace.jsonl" }),
            serde_json::json!({ "kind": "log", "name": "agent-log", "url": "/artifacts/run/agent.log" }),
            serde_json::json!({ "kind": "playwright-trace", "name": "playwright-trace", "url": "/artifacts/run/playwright/trace.zip" }),
            serde_json::json!({ "kind": "screenshot", "name": "home", "url": "/artifacts/run/screenshots/home.png" }),
        ];

        let summary = artifact_summary(&artifacts, None);

        assert!(summary
            .iter()
            .all(|item| item.status == EvidenceArtifactStatus::Ready));
    }

    #[test]
    fn artifact_summary_explains_partial_capture() {
        let artifacts = vec![
            serde_json::json!({ "kind": "trace", "name": "full-trace", "url": "/artifacts/run/full-trace.jsonl" }),
            serde_json::json!({ "kind": "log", "name": "agent-log", "url": "/artifacts/run/agent.log" }),
        ];
        let failure = serde_json::json!({
            "browser_trace_reason": "No Playwright trace was produced because browser tracing tools never ran."
        });

        let summary = artifact_summary(&artifacts, Some(&failure));

        let playwright = summary
            .iter()
            .find(|item| item.kind == "playwright-trace")
            .unwrap();
        assert_eq!(playwright.status, EvidenceArtifactStatus::Missing);
        assert_eq!(
            playwright.reason.as_deref(),
            Some("No Playwright trace was produced because browser tracing tools never ran.")
        );
        let screenshots = summary
            .iter()
            .find(|item| item.kind == "screenshot")
            .unwrap();
        assert_eq!(screenshots.status, EvidenceArtifactStatus::Missing);
    }

    #[test]
    fn stored_run_deserializes_existing_rows_without_archive_field() {
        let stored: StoredRun = serde_json::from_value(serde_json::json!({
            "id": "run-1",
            "flow_id": "flow-1",
            "status": "done",
            "confidence": null,
            "agent_result": "pass",
            "agent_summary": null,
            "report": null,
            "blocked_bucket": null,
            "review_decision": null,
            "review_note": null,
            "created_at": "2026-07-26T00:00:00Z",
            "finished_at": null,
            "reviewed_at": null,
            "manager_current": null,
            "manager_last_result": null,
            "manager_langsmith": null
        }))
        .unwrap();

        assert_eq!(stored.run.id, "run-1");
        assert_eq!(stored.run.agent_result, Some(1.0));
        assert_eq!(stored.run.archived_at, None);
    }

    #[test]
    fn startup_task_includes_report_template_for_agent_answers() {
        let flow = Flow {
            id: "flow-1".to_string(),
            name: "Checkout".to_string(),
            target_url: "https://preview.example".to_string(),
            goal: "Verify checkout".to_string(),
            auth_hint: None,
            success_hint: None,
            report_template: Some(serde_json::json!({
                "questions": [
                    { "id": "reaches_payment", "question": "Can the user reach payment?", "answer_type": "boolean" }
                ]
            })),
            created_at: now_iso(),
        };
        let run = Run {
            id: "run-1".to_string(),
            flow_id: "flow-1".to_string(),
            status: RunStatus::Running,
            confidence: None,
            agent_result: None,
            agent_summary: None,
            report: None,
            report_answers: None,
            blocked_bucket: None,
            review_decision: None,
            review_note: None,
            created_at: now_iso(),
            finished_at: None,
            reviewed_at: None,
            archived_at: None,
        };

        let task = startup_task(&flow, &run);

        assert_eq!(task["report_template"], flow.report_template.unwrap());
    }

    #[test]
    fn startup_task_propagates_adapter_owned_trace_context() {
        let flow = flow_for_test();
        let run = run_for_test();
        let task = startup_task(&flow, &run);

        assert_eq!(task["trace_context"]["run_id"], "run-1");
        assert_eq!(task["trace_context"]["flow_id"], "flow-1");
        assert_eq!(task["trace_context"]["trace_id"], adapter_trace_id(&run.id));
        assert_eq!(task["trace_context"]["traceparent"], adapter_traceparent(&run.id));
    }

    #[test]
    fn evidence_trace_status_separates_local_remote_and_correlation_state() {
        let artifacts = vec![
            serde_json::json!({ "kind": "trace", "name": "full-trace", "url": "/artifacts/run/full-trace.jsonl" }),
            serde_json::json!({ "kind": "log", "name": "agent-log", "url": "/artifacts/run/agent.log" }),
        ];
        let langsmith = Some(serde_json::json!({ "enabled": true, "project": "startup-e2e", "url": "https://smith.langchain.com/r/abc" }));
        let stored = StoredRun {
            trace_id: Some("trace-123".to_string()),
            traceparent: Some("00-trace-123-0000000000000001-01".to_string()),
            harness_job_id: Some("container-123".to_string()),
            ..stored_run_for_test()
        };

        let status = trace_review_status(&stored, &artifacts, langsmith.as_ref());

        assert_eq!(status.trace_status, TraceStatus::Available);
        assert_eq!(status.remote_trace_export_status, RemoteTraceExportStatus::Available);
        assert_eq!(status.trace_correlation_status, TraceCorrelationStatus::Available);
        assert_eq!(status.trace_id.as_deref(), Some("trace-123"));
        assert_eq!(status.harness_job_id.as_deref(), Some("container-123"));
    }

    #[test]
    fn run_timeline_projects_review_relevant_events_and_links_artifacts() {
        let run = run_for_test();
        let artifacts = vec![
            serde_json::json!({ "kind": "trace", "name": "full-trace", "url": "/artifacts/run/full-trace.jsonl" }),
            serde_json::json!({ "kind": "screenshot", "name": "checkout", "url": "/artifacts/run/screenshots/checkout.png" }),
        ];
        let trace = TraceReviewStatus {
            trace_status: TraceStatus::Available,
            trace_status_reason: None,
            remote_trace_export_status: RemoteTraceExportStatus::Unavailable,
            remote_trace_export_status_reason: Some("OTEL_EXPORTER_OTLP_ENDPOINT is not configured".to_string()),
            trace_correlation_status: TraceCorrelationStatus::Degraded,
            trace_correlation_status_reason: Some("harness job id is unavailable".to_string()),
            trace_id: Some("trace-123".to_string()),
            traceparent: Some("00-trace-123-0000000000000001-01".to_string()),
            harness_job_id: None,
        };

        let timeline = run_timeline(&run, &["agent selected checkout path".to_string()], &artifacts, &trace);

        assert_eq!(timeline[0].event_type, "run_started");
        assert!(timeline.iter().any(|event| event.event_type == "agent_event"));
        let screenshot = timeline
            .iter()
            .find(|event| event.event_type == "evidence_capture" && event.label.contains("checkout"))
            .unwrap();
        assert_eq!(screenshot.artifact_url.as_deref(), Some("/artifacts/run/screenshots/checkout.png"));
        assert!(timeline.iter().any(|event| event.event_type == "trace_status"));
    }

    #[test]
    fn merge_from_manager_persists_structured_report_answers() {
        let mut stored = stored_run_for_test();
        let status = serde_json::json!({
            "ok": true,
            "current": null,
            "last_result": null,
            "agent_report": {
                "score": 0.91,
                "summary": "Checkout reached payment.",
                "answers": {
                    "reaches_payment": {
                        "value": true,
                        "confidence": 0.91,
                        "evidence_refs": ["screenshot:payment"]
                    }
                },
                "reported_at": "2026-07-26T00:00:00Z"
            },
            "langsmith": null
        });

        merge_from_manager(&mut stored, &status);

        assert_eq!(stored.run.agent_result, Some(0.91));
        assert_eq!(
            stored.run.report_answers.unwrap()["reaches_payment"]["value"],
            true
        );
    }

    #[test]
    fn merge_from_manager_persists_langsmith_info_from_server_status() {
        let mut stored = stored_run_for_test();

        let status = serde_json::json!({
                "ok": true,
                "current": null,
                "last_result": null,
                "agent_report": null,
                "langsmith": { "enabled": true, "project": "startup-e2e", "url": "https://smith.langchain.com/" }
        });
        merge_from_manager(&mut stored, &status);

        assert_eq!(
            stored.manager_langsmith.as_ref().unwrap()["project"],
            "startup-e2e"
        );
        assert!(!serde_json::to_string(&stored.manager_langsmith)
            .unwrap()
            .contains("API_KEY"));
    }

    #[test]
    fn comparison_selects_latest_completed_prior_run_with_same_key() {
        let current = StoredRun {
            run: Run {
                id: "run-current".to_string(),
                status: RunStatus::Done,
                agent_result: Some(0.9),
                created_at: "2026-07-26T09:20:00Z".to_string(),
                finished_at: Some("2026-07-26T09:25:00Z".to_string()),
                ..run_for_test()
            },
            manager_last_result: Some(comparison_result_for_test()),
            ..stored_run_for_test()
        };
        let older_baseline = StoredRun {
            run: Run {
                id: "run-older".to_string(),
                status: RunStatus::Done,
                agent_result: Some(0.7),
                created_at: "2026-07-26T09:00:00Z".to_string(),
                finished_at: Some("2026-07-26T09:05:00Z".to_string()),
                ..run_for_test()
            },
            manager_last_result: Some(comparison_result_for_test()),
            ..stored_run_for_test()
        };
        let latest_baseline = StoredRun {
            run: Run {
                id: "run-latest".to_string(),
                status: RunStatus::Failed,
                agent_result: Some(0.0),
                created_at: "2026-07-26T09:10:00Z".to_string(),
                finished_at: Some("2026-07-26T09:15:00Z".to_string()),
                ..run_for_test()
            },
            manager_last_result: Some(comparison_result_for_test()),
            ..stored_run_for_test()
        };
        let different_flow = StoredRun {
            run: Run {
                id: "run-other-flow".to_string(),
                flow_id: "flow-other".to_string(),
                status: RunStatus::Done,
                agent_result: Some(1.0),
                finished_at: Some("2026-07-26T09:24:00Z".to_string()),
                ..run_for_test()
            },
            ..stored_run_for_test()
        };

        let comparison = run_comparison(
            &current,
            &[older_baseline, latest_baseline, different_flow, current.clone()],
        );

        assert_eq!(comparison.baseline_run_id.as_deref(), Some("run-latest"));
        assert_eq!(comparison.verdict, ComparisonVerdict::Improved);
        assert_eq!(comparison.comparison_status, ComparisonStatus::Complete);
        assert_eq!(comparison.recommended_action, RecommendedAction::NoAction);
    }

    #[test]
    fn comparison_is_inconclusive_without_compatible_baseline() {
        let current = StoredRun {
            run: Run {
                id: "run-current".to_string(),
                status: RunStatus::Done,
                agent_result: Some(0.9),
                finished_at: Some("2026-07-26T09:25:00Z".to_string()),
                ..run_for_test()
            },
            ..stored_run_for_test()
        };

        let comparison = run_comparison(&current, std::slice::from_ref(&current));

        assert_eq!(comparison.baseline_run_id, None);
        assert_eq!(comparison.verdict, ComparisonVerdict::Inconclusive);
        assert_eq!(comparison.comparison_status, ComparisonStatus::Inconclusive);
        assert_eq!(comparison.reason.as_deref(), Some("no_compatible_baseline"));
        assert_eq!(comparison.recommended_action, RecommendedAction::ManualReview);
    }

    #[test]
    fn comparison_marks_changed_report_questions_partial() {
        let current = StoredRun {
            run: Run {
                id: "run-current".to_string(),
                status: RunStatus::Done,
                agent_result: Some(0.8),
                report_answers: Some(serde_json::json!({ "checkout_works": { "value": true } })),
                finished_at: Some("2026-07-26T09:25:00Z".to_string()),
                ..run_for_test()
            },
            ..stored_run_for_test()
        };
        let baseline = StoredRun {
            run: Run {
                id: "run-baseline".to_string(),
                status: RunStatus::Done,
                agent_result: Some(0.8),
                report_answers: Some(serde_json::json!({ "login_works": { "value": true } })),
                finished_at: Some("2026-07-26T09:15:00Z".to_string()),
                ..run_for_test()
            },
            ..stored_run_for_test()
        };

        let comparison = run_comparison(&current, &[baseline, current.clone()]);

        assert_eq!(comparison.comparison_status, ComparisonStatus::Partial);
        assert_eq!(comparison.reason.as_deref(), Some("report_questions_changed"));
        assert!(comparison
            .meaningful_changes
            .iter()
            .any(|change| change.change_type == "report_answers"));
    }

    fn stored_run_for_test() -> StoredRun {
        StoredRun {
            run: Run {
                id: "run-1".to_string(),
                flow_id: "flow-1".to_string(),
                status: RunStatus::Running,
                confidence: None,
                agent_result: None,
                agent_summary: None,
                report: None,
                report_answers: None,
                blocked_bucket: None,
                review_decision: None,
                review_note: None,
                created_at: now_iso(),
                finished_at: None,
                reviewed_at: None,
                archived_at: None,
            },
            manager_current: None,
            manager_last_result: None,
            manager_langsmith: None,
            trace_id: None,
            traceparent: None,
            harness_job_id: None,
        }
    }

    fn flow_for_test() -> Flow {
        Flow {
            id: "flow-1".to_string(),
            name: "Checkout".to_string(),
            target_url: "https://preview.example".to_string(),
            goal: "Verify checkout".to_string(),
            auth_hint: None,
            success_hint: None,
            report_template: None,
            created_at: now_iso(),
        }
    }

    fn run_for_test() -> Run {
        Run {
            id: "run-1".to_string(),
            flow_id: "flow-1".to_string(),
            status: RunStatus::Running,
            confidence: None,
            agent_result: None,
            agent_summary: None,
            report: None,
            report_answers: None,
            blocked_bucket: None,
            review_decision: None,
            review_note: None,
            created_at: "2026-07-26T00:00:00Z".to_string(),
            finished_at: None,
            reviewed_at: None,
            archived_at: None,
        }
    }

    fn comparison_result_for_test() -> Value {
        serde_json::json!({
            "final_reason": "completed",
            "container": {
                "running": false,
                "exit_code": 0,
                "artifacts": [
                    { "kind": "trace", "name": "full-trace", "url": "/artifacts/run/full-trace.jsonl" }
                ]
            }
        })
    }
}
