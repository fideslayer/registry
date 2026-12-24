use super::result_summary_spans::{span, submit};
use super::*;
use serde_json::json;

#[test]
fn span_count_and_text_length_are_limited() {
    let too_many: Vec<AgentSummarySpan> =
        vec![span("phrase", &json!([])); AgentSummarySpan::MAX_SPANS + 1];
    let (run, result) = submit(too_many);
    assert!(matches!(result, Err(ApiError::BadRequest(_))));
    assert!(run.agent_summary_spans.is_none());

    let at_limit = "a".repeat(AgentSummarySpan::MAX_TEXT_CHARS);
    let (_, result) = submit(vec![span(&at_limit, &json!([]))]);
    result.expect("text at the limit applies");

    let over_limit = "a".repeat(AgentSummarySpan::MAX_TEXT_CHARS + 1);
    let (run, result) = submit(vec![span(&over_limit, &json!([]))]);
    assert!(matches!(result, Err(ApiError::BadRequest(_))));
    assert!(run.agent_summary_spans.is_none());
}

#[test]
fn evidence_count_is_limited() {
    let evidence = |count: usize| -> serde_json::Value {
        serde_json::Value::Array(vec![json!({"kind": "step", "step_key": "open"}); count])
    };
    let (_, result) = submit(vec![span(
        "phrase",
        &evidence(AgentSummarySpan::MAX_EVIDENCE),
    )]);
    result.expect("evidence at the limit applies");

    let (run, result) = submit(vec![span(
        "phrase",
        &evidence(AgentSummarySpan::MAX_EVIDENCE + 1),
    )]);
    assert!(matches!(result, Err(ApiError::BadRequest(_))));
    assert!(run.agent_summary_spans.is_none());
}
