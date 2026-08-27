use super::{
    RemoteTraceExportStatus, Run, RunTimelineEvent, StoredRun, TraceCorrelationStatus,
    TraceReviewStatus, TraceStatus, Value,
};

use crate::modules::api::service::evidence_langsmith::is_langsmith_trace_url;

/// Trace review status operation for the product API server.
pub(crate) fn trace_review_status(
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
