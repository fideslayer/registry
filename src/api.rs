use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use axum::{
    body::Body,
    extract::{Path as AxumPath, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::Utc;
use reqwest::Client;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Settings {
    pub bind_addr: String,
    pub database_path: PathBuf,
    pub artifacts_dir: PathBuf,
    pub manager_base_url: String,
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
        })
    }
}

fn env_or(key: &str, fallback: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| fallback.to_string())
}

pub struct AppState {
    db: Mutex<Connection>,
    settings: Settings,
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
}

pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/flows", get(list_flows).post(create_flow))
        .route("/api/runs", get(list_runs))
        .route("/api/runs/{flow_id}/start", post(start_run))
        .route("/api/runs/{run_id}/evidence", get(get_evidence))
        .route("/api/runs/{run_id}/stop", post(stop_run))
        .route("/api/runs/{run_id}/review", post(review_run))
        .route("/artifacts/{*path}", get(artifact))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

#[derive(Debug, Serialize, Deserialize)]
pub struct HealthResponse {
    ok: bool,
    service: &'static str,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        ok: true,
        service: "api",
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Flow {
    id: String,
    name: String,
    target_url: String,
    goal: String,
    auth_hint: Option<String>,
    success_hint: Option<String>,
    created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateFlowRequest {
    name: Option<String>,
    target_url: String,
    goal: String,
    auth_hint: Option<String>,
    success_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Run {
    id: String,
    flow_id: String,
    status: RunStatus,
    confidence: Option<f64>,
    agent_result: Option<AgentResult>,
    agent_summary: Option<String>,
    report: Option<String>,
    blocked_bucket: Option<String>,
    review_decision: Option<ReviewDecision>,
    review_note: Option<String>,
    created_at: String,
    finished_at: Option<String>,
    reviewed_at: Option<String>,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Initializing,
    Running,
    Done,
    Blocked,
    Stopped,
    Failed,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AgentResult {
    Pass,
    Failed,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReviewDecision {
    Pass,
    Exception,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StoredRun {
    #[serde(flatten)]
    run: Run,
    manager_current: Option<Value>,
    manager_last_result: Option<Value>,
    manager_langsmith: Option<Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Evidence {
    run: Run,
    logs: Vec<String>,
    artifacts: Vec<Value>,
    langsmith: Option<Value>,
    manager: EvidenceManager,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EvidenceManager {
    current: Option<Value>,
    last_result: Option<Value>,
}

#[derive(Debug, Deserialize)]
pub struct ReviewRequest {
    decision: ReviewDecision,
    note: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct StopRequest {}

async fn list_flows(State(state): State<Arc<AppState>>) -> Result<Json<Vec<Flow>>, ApiError> {
    let db = state.db.lock().map_err(|_| ApiError::StatePoisoned)?;
    Ok(Json(load_flows(&db)?))
}

async fn create_flow(
    State(state): State<Arc<AppState>>,
    Json(request): Json<CreateFlowRequest>,
) -> Result<Json<Flow>, ApiError> {
    if request.target_url.trim().is_empty() {
        return Err(ApiError::BadRequest("target_url is required".to_string()));
    }
    if request.goal.trim().is_empty() {
        return Err(ApiError::BadRequest("goal is required".to_string()));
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
        created_at: now_iso(),
    };

    let db = state.db.lock().map_err(|_| ApiError::StatePoisoned)?;
    save_flow(&db, &flow)?;
    Ok(Json(flow))
}

async fn list_runs(State(state): State<Arc<AppState>>) -> Result<Json<Vec<Run>>, ApiError> {
    if let Err(err) = refresh_running_run(&state).await {
        eprintln!("failed to refresh running run: {err}");
    }
    let db = state.db.lock().map_err(|_| ApiError::StatePoisoned)?;
    Ok(Json(
        load_runs(&db)?.into_iter().map(|item| item.run).collect(),
    ))
}

async fn start_run(
    State(state): State<Arc<AppState>>,
    AxumPath(flow_id): AxumPath<String>,
) -> Result<Json<Run>, ApiError> {
    let flow = {
        let db = state.db.lock().map_err(|_| ApiError::StatePoisoned)?;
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
            blocked_bucket: None,
            review_decision: None,
            review_note: None,
            created_at: now_iso(),
            finished_at: None,
            reviewed_at: None,
        },
        manager_current: None,
        manager_last_result: None,
        manager_langsmith: None,
    };

    {
        let db = state.db.lock().map_err(|_| ApiError::StatePoisoned)?;
        save_run(&db, &stored)?;
    }

    let run_prefix = stored.run.id.chars().take(8).collect::<String>();
    let manager_start = serde_json::json!({
        "name": format!("startup-run-{run_prefix}"),
        "env": {
            "BRIDGE_STARTUP_TASK_JSON": serde_json::to_string(&startup_task(&flow, &stored.run))?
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

    let db = state.db.lock().map_err(|_| ApiError::StatePoisoned)?;
    save_run(&db, &stored)?;
    Ok(Json(stored.run))
}

async fn get_evidence(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
) -> Result<Json<Evidence>, ApiError> {
    if let Err(err) = refresh_running_run(&state).await {
        eprintln!("failed to refresh running run: {err}");
    }
    let stored = {
        let db = state.db.lock().map_err(|_| ApiError::StatePoisoned)?;
        load_run(&db, &run_id)?.ok_or(ApiError::NotFound)?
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

    Ok(Json(Evidence {
        run: stored.run,
        logs,
        artifacts,
        langsmith: stored.manager_langsmith,
        manager: EvidenceManager {
            current: stored.manager_current,
            last_result: stored.manager_last_result,
        },
    }))
}

async fn stop_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    Json(_request): Json<StopRequest>,
) -> Result<Json<Run>, ApiError> {
    let mut stored = {
        let db = state.db.lock().map_err(|_| ApiError::StatePoisoned)?;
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

    let db = state.db.lock().map_err(|_| ApiError::StatePoisoned)?;
    save_run(&db, &stored)?;
    Ok(Json(stored.run))
}

async fn review_run(
    State(state): State<Arc<AppState>>,
    AxumPath(run_id): AxumPath<String>,
    Json(request): Json<ReviewRequest>,
) -> Result<Json<Run>, ApiError> {
    let mut stored = {
        let db = state.db.lock().map_err(|_| ApiError::StatePoisoned)?;
        load_run(&db, &run_id)?.ok_or(ApiError::NotFound)?
    };
    stored.run.review_decision = Some(request.decision);
    stored.run.review_note = empty_to_none(request.note);
    stored.run.reviewed_at = Some(now_iso());

    let db = state.db.lock().map_err(|_| ApiError::StatePoisoned)?;
    save_run(&db, &stored)?;
    Ok(Json(stored.run))
}

async fn artifact(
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

async fn refresh_running_run(state: &Arc<AppState>) -> Result<(), ApiError> {
    let running = {
        let db = state.db.lock().map_err(|_| ApiError::StatePoisoned)?;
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

    let db = state.db.lock().map_err(|_| ApiError::StatePoisoned)?;
    save_run(&db, &stored)?;
    Ok(())
}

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
        stored.run.agent_result =
            agent_report
                .get("status")
                .and_then(Value::as_str)
                .map(|status| {
                    if status == "pass" {
                        AgentResult::Pass
                    } else {
                        AgentResult::Failed
                    }
                });
        stored.run.agent_summary = agent_report
            .get("summary")
            .and_then(Value::as_str)
            .map(ToString::to_string)
            .or_else(|| stored.run.agent_summary.clone());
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

fn infer_run_status(
    source: Option<&Value>,
    result: Option<&Value>,
    agent_result: Option<AgentResult>,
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
    if let Some(agent_result) = agent_result {
        return match agent_result {
            AgentResult::Pass => RunStatus::Done,
            AgentResult::Failed => RunStatus::Failed,
        };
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

fn status_from_current(current: Option<&Value>) -> Value {
    serde_json::json!({ "ok": true, "current": current, "last_result": null, "agent_report": null, "langsmith": null })
}

fn extract_artifacts(current: Option<&Value>, last_result: Option<&Value>) -> Vec<Value> {
    current
        .and_then(|value| value.get("artifacts"))
        .or_else(|| last_result.and_then(|value| value.get("container")?.get("artifacts")))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn describe_report(current: Option<&Value>, last_result: Option<&Value>) -> Option<String> {
    if let Some(current) = current {
        return Some(describe_snapshot(current));
    }
    last_result.map(|result| {
        let final_reason = result
            .get("final_reason")
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        let snapshot = result
            .get("container")
            .map(describe_snapshot)
            .unwrap_or_default();
        let logs = result
            .get("container")
            .and_then(extract_logs)
            .unwrap_or_default()
            .join("\n");
        [format!("final reason: {final_reason}"), snapshot, logs]
            .into_iter()
            .filter(|part| !part.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n\n")
    })
}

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

fn startup_task(flow: &Flow, run: &Run) -> Value {
    serde_json::json!({
        "prompt": flow.goal,
        "target_url": flow.target_url,
        "auth_hint": flow.auth_hint,
        "success_hint": flow.success_hint,
        "flow_id": flow.id,
        "flow_name": flow.name,
        "run_id": run.id,
        "artifacts_dir": "/artifacts"
    })
}

fn extract_logs(value: &Value) -> Option<Vec<String>> {
    value.get("logs_tail")?.as_array().map(|items| {
        items
            .iter()
            .filter_map(Value::as_str)
            .map(ToString::to_string)
            .collect()
    })
}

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

fn load_flows(db: &Connection) -> Result<Vec<Flow>, ApiError> {
    let mut statement = db.prepare("SELECT data FROM flows ORDER BY created_at DESC")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    rows.map(|row| Ok(serde_json::from_str(&row?)?)).collect()
}

fn load_flow(db: &Connection, id: &str) -> Result<Option<Flow>, ApiError> {
    let data: Option<String> = db
        .query_row("SELECT data FROM flows WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .optional()?;
    data.map(|value| Ok(serde_json::from_str(&value)?))
        .transpose()
}

fn save_flow(db: &Connection, flow: &Flow) -> Result<(), ApiError> {
    db.execute(
        "INSERT OR REPLACE INTO flows (id, data, created_at) VALUES (?1, ?2, ?3)",
        params![flow.id, serde_json::to_string(flow)?, flow.created_at],
    )?;
    Ok(())
}

fn load_runs(db: &Connection) -> Result<Vec<StoredRun>, ApiError> {
    let mut statement = db.prepare("SELECT data FROM runs ORDER BY created_at DESC")?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    rows.map(|row| Ok(serde_json::from_str(&row?)?)).collect()
}

fn load_run(db: &Connection, id: &str) -> Result<Option<StoredRun>, ApiError> {
    let data: Option<String> = db
        .query_row("SELECT data FROM runs WHERE id = ?1", [id], |row| {
            row.get(0)
        })
        .optional()?;
    data.map(|value| Ok(serde_json::from_str(&value)?))
        .transpose()
}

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

fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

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

fn truncate(value: &str, max_chars: usize) -> String {
    value.chars().take(max_chars).collect()
}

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
pub enum ApiError {
    #[error("bad request: {0}")]
    BadRequest(String),
    #[error("not found")]
    NotFound,
    #[error("application state lock is poisoned")]
    StatePoisoned,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Db(#[from] rusqlite::Error),
    #[error(transparent)]
    Serde(#[from] serde_json::Error),
    #[error(transparent)]
    Http(#[from] reqwest::Error),
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match self {
            ApiError::BadRequest(_) | ApiError::Serde(_) => StatusCode::BAD_REQUEST,
            ApiError::NotFound => StatusCode::NOT_FOUND,
            ApiError::StatePoisoned | ApiError::Io(_) | ApiError::Db(_) | ApiError::Http(_) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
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
            infer_run_status(Some(&snapshot), None, Some(AgentResult::Failed)),
            RunStatus::Failed
        );
    }

    #[test]
    fn artifact_path_rejects_parent_dir() {
        let path = PathBuf::from("../secret");
        assert!(path
            .components()
            .any(|component| matches!(component, std::path::Component::ParentDir)));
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
    fn merge_from_manager_persists_langsmith_info_from_server_status() {
        let mut stored = StoredRun {
            run: Run {
                id: "run-1".to_string(),
                flow_id: "flow-1".to_string(),
                status: RunStatus::Running,
                confidence: None,
                agent_result: None,
                agent_summary: None,
                report: None,
                blocked_bucket: None,
                review_decision: None,
                review_note: None,
                created_at: now_iso(),
                finished_at: None,
                reviewed_at: None,
            },
            manager_current: None,
            manager_last_result: None,
            manager_langsmith: None,
        };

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
}
