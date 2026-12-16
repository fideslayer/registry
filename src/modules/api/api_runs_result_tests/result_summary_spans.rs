use super::*;
use serde_json::json;

/// Decodes a span from its wire form, so the test also covers the JSON shape.
fn span(text: &str, evidence: &serde_json::Value) -> AgentSummarySpan {
    serde_json::from_value(json!({"text": text, "flow_id": "flow-1", "evidence": evidence}))
        .expect("span decodes")
}

fn submit(spans: Vec<AgentSummarySpan>) -> (Run, Result<(), ApiError>) {
    let mut run = local_agent_run();
    let mut request = result_request(vec![step("open", StepStatus::Passed, vec![])]);
    request.agent_summary_spans = Some(spans);
    let result = apply_run_result(&mut run, request);
    (run, result)
}

#[test]
fn spans_with_mixed_evidence_are_stored_and_form_the_summary() {
    let evidence = json!([
        {"kind": "step", "step_key": "open"},
        {"kind": "video", "artifact_id": "vid", "start_ms": 5, "end_ms": 9},
        {"kind": "log", "artifact_id": "log", "start_line": 3, "end_line": 8}
    ]);
    let spans = vec![
        span("Checkout opened", &evidence),
        span(" and paid.", &json!([])),
    ];

    let (run, result) = submit(spans.clone());

    result.expect("spans apply");
    assert_eq!(run.agent_summary_spans, Some(spans));
    assert_eq!(
        run.agent_summary.as_deref(),
        Some("Checkout opened and paid.")
    );
}

#[test]
fn unknown_step_or_bad_range_is_rejected() {
    let unknown = json!([{"kind": "step", "step_key": "missing"}]);
    let backwards = json!([{"kind": "video", "artifact_id": "vid", "start_ms": 9, "end_ms": 5}]);
    for bad in [unknown, backwards] {
        let (run, result) = submit(vec![span("phrase", &bad)]);
        assert!(matches!(result, Err(ApiError::BadRequest(_))));
        assert!(run.agent_summary_spans.is_none());
    }
}

#[test]
fn plain_result_without_spans_still_applies() {
    let mut run = local_agent_run();
    apply_run_result(
        &mut run,
        result_request(vec![step("open", StepStatus::Passed, vec![])]),
    )
    .expect("plain result applies");
    assert!(run.agent_summary_spans.is_none());
}
