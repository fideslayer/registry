use super::{
    EvidenceArtifactStatus, EvidenceArtifactSummary, RemoteTraceExportStatus, Run,
    RunTimelineEvent, StoredRun, TraceCorrelationStatus, TraceReviewStatus, TraceStatus, Value,
};

use crate::modules::api::service::evidence_route::is_langsmith_trace_url;

/// Extract artifacts operation for the product API server.
pub(crate) fn extract_artifacts(
    current: Option<&Value>,
    last_result: Option<&Value>,
) -> Vec<Value> {
    current
        .and_then(|value| value.get("artifacts"))
        .or_else(|| last_result.and_then(|value| value.get("container")?.get("artifacts")))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// Artifact summary operation for the product API server.
pub(crate) fn artifact_summary(
    artifacts: &[Value],
    failure: Option<&Value>,
) -> Vec<EvidenceArtifactSummary> {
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
pub(crate) fn artifact_summary_item(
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
pub(crate) fn describe_report(
    current: Option<&Value>,
    last_result: Option<&Value>,
) -> Option<String> {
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
pub(crate) fn runtime_failure(result: &Value) -> Option<&Value> {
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

/// Run timeline operation for the product API server.
pub(crate) fn run_timeline(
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
pub(crate) fn extract_logs(value: &Value) -> Option<Vec<String>> {
    value.get("logs_tail")?.as_array().map(|items| {
        items
            .iter()
            .filter_map(Value::as_str)
            .map(ToString::to_string)
            .collect()
    })
}
