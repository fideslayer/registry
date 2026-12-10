use axum::http::HeaderMap;

use super::{
    artifact_manifest, artifact_status, artifact_summary, enrich_langsmith_trace_url,
    extract_artifacts, extract_logs, load_flow, load_run, load_runs, parallelism_review,
    parent_review_result, require_system_action, required_flow_system_id, run_comparison,
    run_progress, run_timeline, runtime_failure, trace_review_status, ApiError, AppState, Arc,
    Evidence, EvidenceManager,
};
use crate::modules::api::action_origin_read::load_run_actors;
use crate::modules::api::run_response::RunActorFields;
use crate::modules::api::service::{
    evidence_adapter_status::adapter_status_snapshot,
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
    let (stored, all_runs) = state.with_db(|db| {
        let stored = load_run(db, run_id)?.ok_or(ApiError::NotFound)?;
        let all_runs = load_runs(db)?;
        Ok((stored, all_runs))
    })?;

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
    let flow = state.with_db(|db| load_flow(db, &stored.run.flow_id)?.ok_or(ApiError::NotFound))?;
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
    let actors = RunActorFields::new(
        state.with_db(|db| load_run_actors(db, &stored.run.id))?,
    );
    let run = stored.run;

    Ok(Evidence {
        run,
        actors,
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
