use super::{
    adapter_trace_context, adapter_trace_id, adapter_traceparent, now_iso, save_run, startup_task,
    AppState, DeploymentEnvironment, EnvironmentRef, EnvironmentSettings, Flow, Report, Run,
    RunStatus, RunTrigger, StoredRun, Uuid,
};
/// Provides selected deployment-environment lookup for run creation.
#[path = "runs.create.environment.rs"]
mod create_environment;
use crate::modules::api::service::{ApiError, RunGithubContext};
#[path = "runs.create.github_context.rs"]
/// Persists GitHub pull request context on a created Run.
mod github_context;
use github_context::github_pr_number;

#[path = "runs.create.transaction.rs"]
/// Saves a Run and its GitHub context in one database transaction.
mod transaction;
use transaction::save_run_atomically;

#[path = "runs.create.manager_start.rs"]
/// Contains runtime-manager startup request and failure handling.
mod manager_start;
pub(crate) use manager_start::start_manager_run;

#[path = "runs.create.payload.rs"]
/// Contains runtime-manager startup payload construction.
mod manager_payload;
pub(crate) use manager_payload::manager_start_payload;

/// Options used when creating a run through the shared enqueue path.
pub(crate) struct CreateRunOptions {
    /// Canonical System-scoped deployment Environment selected for this Run.
    pub(crate) environment: Option<EnvironmentRef>,
    /// GitHub pull request context recorded for PR validation lookups.
    pub(crate) github: Option<RunGithubContext>,
}

/// Creates and persists a Ready flow Run before any manager startup, then updates the check.
pub(crate) async fn create_stored_run_for_flow(
    state: &std::sync::Arc<AppState>,
    flow: &Flow,
    options: CreateRunOptions,
) -> Result<StoredRun, ApiError> {
    let stored = save_ready_run(state, flow, options)?;
    crate::modules::api::service::github_app_checks::publish_pr_check(state, &stored.run.id);
    Ok(stored)
}

/// Persists a Ready Run without updating the check, so a batch can update it once.
pub(crate) fn save_ready_run(
    state: &AppState,
    flow: &Flow,
    options: CreateRunOptions,
) -> Result<StoredRun, ApiError> {
    let github = options.github.clone();
    let pr_number = github.as_ref().map(github_pr_number).transpose()?;
    let mut stored = stored_run(flow, options);
    stored.trace_id = Some(adapter_trace_id(&stored.run.id));
    stored.traceparent = Some(adapter_traceparent(&stored.run.id));
    state.with_db(|db| save_run_atomically(db, &stored, github.as_ref().zip(pr_number)))?;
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
            reviewer_kind: None,
            archived_at: None,
            deleted_at: None,
            trigger: RunTrigger::Manual,
            environment: options.environment,
            execution_target: None,
            steps: None,
            evidence_strength: None,
            agent_summary_spans: None,
            usage: None,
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
