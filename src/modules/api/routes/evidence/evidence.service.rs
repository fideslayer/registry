use axum::http::HeaderMap;

use super::{
    artifact_manifest, artifact_status, artifact_summary, enrich_langsmith_trace_url,
    extract_artifacts, extract_logs, load_flow, load_run, load_runs, parallelism_review,
    parent_review_result, require_system_action, required_flow_system_id, run_comparison,
    run_progress, run_timeline, runtime_failure, trace_review_status, AdapterArtifactStatus,
    AdapterHealth, AdapterJobStatus, AdapterStatusSnapshot, ApiError, AppState, Arc, Evidence,
    EvidenceManager, StoredRun, Value,
};
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, runs_status::refresh_running_run,
};

/// Refreshes a run, authorizes evidence access, and builds its evidence bundle.
pub(crate) async fn evidence_bundle(
    state: &Arc<AppState>,
    headers: &HeaderMap,
    run_id: &str,
) -> Result<Evidence, ApiError> {
    if let Err(err) = refresh_running_run(state).await {
        eprintln!("failed to refresh running run: {err}");
    }
    let (stored, all_runs) = {
        let mut db = state.lock_db()?;
        let stored = load_run(&mut db, run_id)?.ok_or(ApiError::NotFound)?;
        let all_runs = load_runs(&mut db)?;
        drop(db);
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
    let failure = stored
        .manager_last_result
        .as_ref()
        .and_then(runtime_failure);
    let artifact_summary = artifact_summary(&artifacts, failure);
    let artifact_manifest = artifact_manifest(&stored, &artifacts, failure);
    let artifact_status = artifact_status(&artifact_manifest, &artifact_summary);

    let langsmith =
        enrich_langsmith_trace_url(state, stored.manager_langsmith.clone(), &stored.run.id).await;
    let trace = trace_review_status(&stored, &artifacts, langsmith.as_ref());
    let run_timeline = run_timeline(&stored.run, &logs, &artifacts, &trace);
    let run_progress = run_progress(&stored, &artifact_summary, &run_timeline);
    let comparison = run_comparison(&stored, &all_runs);
    let flow = {
        let mut db = state.lock_db()?;
        load_flow(&mut db, &stored.run.flow_id)?.ok_or(ApiError::NotFound)?
    };
    require_system_action(
        state,
        headers,
        required_flow_system_id(&flow)?,
        SystemAction::ViewReport,
    )
    .await?;
    let parallelism = parallelism_review(&flow, &stored);
    let parent_review = parent_review_result(&stored, &comparison, &parallelism);
    let adapter_status = adapter_status_snapshot(&stored);
    let run = stored.run;

    Ok(Evidence {
        run,
        logs,
        artifacts,
        artifact_summary,
        artifact_manifest,
        artifact_status,
        run_timeline,
        run_progress,
        trace,
        comparison,
        parallelism,
        parent_review,
        adapter_status,
        langsmith,
        manager: EvidenceManager {
            current: stored.manager_current,
            last_result: stored.manager_last_result,
        },
    })
}

/// Adapter status snapshot operation for the product API server.
pub(crate) fn adapter_status_snapshot(stored: &StoredRun) -> AdapterStatusSnapshot {
    if is_legacy_container_snapshot(stored) {
        return AdapterStatusSnapshot {
            adapter_status: AdapterHealth::NotApplicable,
            namespace: None,
            job_name: None,
            job_status: AdapterJobStatus::NotApplicable,
            pod_status_summary: None,
            artifact_status: docker_artifact_status(stored),
            last_transition_at: None,
            reason: Some("legacy_runtime_snapshot".to_string()),
            message: Some("Legacy runtime snapshot has no Kubernetes adapter status.".to_string()),
            diagnostic_refs: Vec::new(),
        };
    }

    let kubernetes = stored
        .manager_current
        .as_ref()
        .and_then(|value| value.get("kubernetes"))
        .or_else(|| {
            stored
                .manager_last_result
                .as_ref()
                .and_then(|value| value.get("kubernetes"))
        });
    let Some(kubernetes) = kubernetes else {
        return AdapterStatusSnapshot {
            adapter_status: AdapterHealth::Unavailable,
            namespace: None,
            job_name: None,
            job_status: AdapterJobStatus::Unknown,
            pod_status_summary: None,
            artifact_status: AdapterArtifactStatus::Missing,
            last_transition_at: None,
            reason: Some("kubernetes_status_unavailable".to_string()),
            message: None,
            diagnostic_refs: Vec::new(),
        };
    };

    AdapterStatusSnapshot {
        adapter_status: adapter_health(kubernetes.get("adapter_status")),
        namespace: string_field(kubernetes, "namespace"),
        job_name: string_field(kubernetes, "job_name"),
        job_status: adapter_job_status(kubernetes.get("job_status")),
        pod_status_summary: string_field(kubernetes, "pod_status_summary"),
        artifact_status: adapter_artifact_status(kubernetes.get("artifact_status")),
        last_transition_at: string_field(kubernetes, "last_transition_at"),
        reason: string_field(kubernetes, "reason"),
        message: string_field(kubernetes, "message"),
        diagnostic_refs: string_array_field(kubernetes, "diagnostic_refs"),
    }
}

/// Returns whether manager state represents a legacy container runtime snapshot.
fn is_legacy_container_snapshot(stored: &StoredRun) -> bool {
    runtime_status(stored).is_some_and(|status| {
        status.get("container_id").is_some()
            || status.get("inspect").is_some()
            || status.get("artifacts").is_some()
            || status.get("exit_code").is_some()
    })
}

/// Returns the best artifact status for a legacy container runtime snapshot.
fn docker_artifact_status(stored: &StoredRun) -> AdapterArtifactStatus {
    runtime_status(stored)
        .and_then(|status| status.get("artifacts"))
        .and_then(Value::as_array)
        .filter(|artifacts| !artifacts.is_empty())
        .map_or(AdapterArtifactStatus::NotApplicable, |_| {
            AdapterArtifactStatus::Available
        })
}

/// Returns current runtime state or completed container result for a run.
fn runtime_status(stored: &StoredRun) -> Option<&Value> {
    stored.manager_current.as_ref().or_else(|| {
        stored
            .manager_last_result
            .as_ref()
            .and_then(|result| result.get("container"))
            .or(stored.manager_last_result.as_ref())
    })
}

/// String field operation for the product API server.
fn string_field(value: &Value, key: &str) -> Option<String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(ToString::to_string)
}

/// String array field operation for the product API server.
fn string_array_field(value: &Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .filter(|item| !item.trim().is_empty())
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Adapter health operation for the product API server.
fn adapter_health(value: Option<&Value>) -> AdapterHealth {
    match value.and_then(Value::as_str) {
        Some("available") => AdapterHealth::Available,
        Some("degraded") => AdapterHealth::Degraded,
        Some("not_applicable") => AdapterHealth::NotApplicable,
        _ => AdapterHealth::Unavailable,
    }
}

/// Adapter job status operation for the product API server.
fn adapter_job_status(value: Option<&Value>) -> AdapterJobStatus {
    match value.and_then(Value::as_str) {
        Some("pending") => AdapterJobStatus::Pending,
        Some("running") => AdapterJobStatus::Running,
        Some("complete") => AdapterJobStatus::Complete,
        Some("failed") => AdapterJobStatus::Failed,
        Some("timed_out") => AdapterJobStatus::TimedOut,
        Some("not_applicable") => AdapterJobStatus::NotApplicable,
        _ => AdapterJobStatus::Unknown,
    }
}

/// Adapter artifact status operation for the product API server.
fn adapter_artifact_status(value: Option<&Value>) -> AdapterArtifactStatus {
    match value.and_then(Value::as_str) {
        Some("available" | "uploaded" | "complete") => AdapterArtifactStatus::Available,
        Some("degraded") => AdapterArtifactStatus::Degraded,
        Some("not_applicable") => AdapterArtifactStatus::NotApplicable,
        _ => AdapterArtifactStatus::Missing,
    }
}
