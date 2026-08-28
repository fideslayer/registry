use super::{
    RemoteTraceExportStatus, Run, RunTimelineEvent, StoredRun, TraceCorrelationStatus,
    TraceReviewStatus, TraceStatus, Value,
};

#[path = "evidence.trace.status.rs"]
/// Module containing trace-review status projection behavior for the product API server.
mod status;
#[path = "evidence.trace.timeline.rs"]
/// Module containing run-timeline projection behavior for the product API server.
mod timeline;

pub(crate) use status::trace_review_status;
pub(crate) use timeline::run_timeline;

/// Extract logs operation for the product API server.
pub(crate) fn extract_logs(value: &Value) -> Option<Vec<String>> {
    value.get("logs_tail")?.as_array().map(|items| {
        items
            .iter()
            .filter_map(Value::as_str)
            .map(ToString::to_string)
            .collect()
    })
}
