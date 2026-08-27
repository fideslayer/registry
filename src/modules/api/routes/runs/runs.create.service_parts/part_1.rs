use axum::http::HeaderMap;
use serde_json::Value;

use super::{
    adapter_trace_context, adapter_trace_id, adapter_traceparent, load_environment_settings,
    load_reports, now_iso, save_run, startup_task, AppState, DeploymentEnvironment, EnvironmentRef,
    EnvironmentSettings, Flow, Run, RunStatus, RunTrigger, StoredRun, Uuid,
};

use crate::modules::api::service::runs_status::{merge_from_manager, status_from_current};
use crate::modules::api::service::ApiError;

/// Options used when creating a run through the shared enqueue path.
pub(crate) struct CreateRunOptions {
    /// Canonical System-scoped deployment Environment selected for this Run.
    pub(crate) environment: Option<EnvironmentRef>,
}

/// Creates and persists a Ready flow Run before any manager startup.
pub(crate) async fn create_stored_run_for_flow(
    state: &AppState,
    flow: &Flow,
    options: CreateRunOptions,
) -> Result<StoredRun, ApiError> {
    let mut stored = stored_run(flow, options);
    stored.trace_id = Some(adapter_trace_id(&stored.run.id));
    stored.traceparent = Some(adapter_traceparent(&stored.run.id));
    state.with_db(|db| save_run(db, &stored))?;
    Ok(stored)
}

/// Builds the initial stored run record before manager startup.
fn stored_run(flow: &Flow, options: CreateRunOptions) -> StoredRun {
    StoredRun {
        run: Run {
            id: Uuid::new_v4().to_string(),
            flow_id: flow.id.clone(),
            status: RunStatus::Ready,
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
            deleted_at: None,
            trigger: RunTrigger::Manual,
            environment: options.environment,
            execution_target: None,
        },
        manager_current: None,
        manager_last_result: None,
        manager_langsmith: None,
        trace_id: None,
        traceparent: None,
        harness_job_id: None,
        child_results: None,
    }
}
