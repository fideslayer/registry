use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use axum::http::HeaderMap;
use opentelemetry::{
    global,
    metrics::{Counter, Meter},
};

use super::evidence_run_actors::run_actor_fields;
use super::evidence_report::{artifact_summary_for_flow, flow_uses_browser};
use super::evidence_requirements_store::load_requirements;
use super::{
    artifact_manifest, artifact_status, enrich_langsmith_trace_url, extract_artifacts,
    extract_logs, load_run, load_runs, parallelism_review, parent_review_result, run_comparison,
    run_progress, run_timeline, runtime_failure, trace_review_status, ApiError, AppState, Arc,
    Evidence, EvidenceManager, EvidenceRun,
};
use crate::modules::api::service::{
    evidence_adapter_status::adapter_status_snapshot,
    runs_lifecycle_service::artifact_upload_controller::lookup::load_run_artifacts,
    runs_status::refresh_running_run,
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
    let (stored, all_runs, uploads) = state.with_db(|db| {
        let stored = load_run(db, run_id)?.ok_or(ApiError::NotFound)?;
        let all_runs = load_runs(db)?;
        let uploads = load_run_artifacts(db, run_id)?;
        Ok((stored, all_runs, uploads))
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
    let mut artifacts = extract_artifacts(
        stored.manager_current.as_ref(),
        stored.manager_last_result.as_ref(),
    );
    artifacts.extend(uploads);
    let failure = stored
        .manager_last_result
        .as_ref()
        .and_then(runtime_failure);
    let flow = super::evidence_service_authorization::authorize_evidence_access(
        state,
        headers,
        &stored.run.flow_id,
    )
    .await?;
    let requirements = state.with_db(|db| load_requirements(db, &stored.run.flow_id))?;
    let uses_browser = flow_uses_browser(&flow.instructions, &requirements);
    tracing::debug!(flow_id = %stored.run.flow_id, uses_browser, "evidence flow browser check");
    if !uses_browser {
        let mut seen = api_only_seen().lock().unwrap_or_else(|poisoned| {
            tracing::warn!("api-only flow set lock was poisoned, recovering");
            poisoned.into_inner()
        });
        if first_api_only_sighting(&mut seen, &stored.run.flow_id) {
            api_only_flows().add(1, &[]);
        }
    }
    let artifact_summary = artifact_summary_for_flow(&artifacts, failure, uses_browser);
    let artifact_manifest = artifact_manifest(&stored, &artifacts, failure);
    let artifact_status = artifact_status(&artifact_manifest, &artifact_summary);

    let langsmith =
        enrich_langsmith_trace_url(state, stored.manager_langsmith.clone(), &stored.run.id).await;
    let trace = trace_review_status(&stored, &artifacts, langsmith.as_ref());
    let run_timeline = run_timeline(&stored.run, &logs, &artifacts, &trace);
    let run_progress = run_progress(&stored, &artifact_summary, &run_timeline);
    let comparison = run_comparison(&stored, &all_runs);
    let parallelism = parallelism_review(&flow, &stored);
    let parent_review = parent_review_result(&stored, &comparison, &parallelism);
    let actors = run_actor_fields(state, &stored.run.id)?;
    Ok(Evidence {
        adapter_status: adapter_status_snapshot(&stored),
        run: EvidenceRun::load(state, stored.run)?,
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
        langsmith,
        manager: EvidenceManager {
            current: stored.manager_current,
            last_result: stored.manager_last_result,
        },
    })
}

/// Flow ids already counted as API-only, so each Flow counts once per process.
// shortcut: the set grows for the process lifetime, bound it or move dedup to storage when flow counts grow large
fn api_only_seen() -> &'static Mutex<HashSet<String>> {
    static SEEN: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    SEEN.get_or_init(|| Mutex::new(HashSet::new()))
}

/// Records a Flow id and returns true only the first time it is seen.
fn first_api_only_sighting(seen: &mut HashSet<String>, flow_id: &str) -> bool {
    seen.insert(flow_id.to_string())
}

/// Counts evidence Flows that skip browser evidence, on the global meter.
/// The counter binds the meter of its first call, so call it only after telemetry init.
fn api_only_flows() -> &'static Counter<u64> {
    static API_ONLY: OnceLock<Counter<u64>> = OnceLock::new();
    API_ONLY.get_or_init(|| api_only_counter(&global::meter("fideslayer-registry")))
}

fn api_only_counter(meter: &Meter) -> Counter<u64> {
    meter
        .u64_counter("registry.evidence.api_only_flow")
        .with_description(
            "Evidence Flows classified as API-only, so browser evidence is not required",
        )
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;
    use opentelemetry::metrics::MeterProvider as _;
    use opentelemetry_sdk::metrics::data::{
        AggregatedMetrics, MetricData, ResourceMetrics, ScopeMetrics, SumDataPoint,
    };
    use opentelemetry_sdk::metrics::{InMemoryMetricExporter, PeriodicReader, SdkMeterProvider};

    #[test]
    fn api_only_counter_records_one_value() {
        let exporter = InMemoryMetricExporter::default();
        let provider = SdkMeterProvider::builder()
            .with_reader(PeriodicReader::builder(exporter.clone()).build())
            .build();
        api_only_counter(&provider.meter("registry-test")).add(1, &[]);
        provider.force_flush().expect("flush metrics");
        let metrics = exporter.get_finished_metrics().expect("finished metrics");
        let count: u64 = metrics
            .iter()
            .flat_map(ResourceMetrics::scope_metrics)
            .flat_map(ScopeMetrics::metrics)
            .filter(|metric| metric.name() == "registry.evidence.api_only_flow")
            .map(|metric| match metric.data() {
                AggregatedMetrics::U64(MetricData::Sum(sum)) => {
                    sum.data_points().map(SumDataPoint::value).sum()
                }
                _ => 0,
            })
            .sum();
        assert_eq!(count, 1, "one value recorded: {metrics:?}");
    }

    #[test]
    fn api_only_flow_counts_once_per_flow() {
        let mut seen = HashSet::new();

        assert!(first_api_only_sighting(&mut seen, "flow-a"));
        assert!(!first_api_only_sighting(&mut seen, "flow-a"));
        assert!(first_api_only_sighting(&mut seen, "flow-b"));
    }
}
