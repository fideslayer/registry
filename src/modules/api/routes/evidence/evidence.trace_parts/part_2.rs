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
