use super::result_summary_spans::{span, submit};
use super::*;
use serde_json::json;

fn span_with_flow(
    text: &str,
    flow_id: Option<&str>,
    evidence: &serde_json::Value,
) -> AgentSummarySpan {
    serde_json::from_value(json!({"text": text, "flow_id": flow_id, "evidence": evidence}))
        .expect("span decodes")
}

#[test]
fn empty_list_is_accepted_and_stored_as_no_spans() {
    let (run, result) = submit(Vec::new());

    result.expect("empty list applies");
    assert_eq!(run.agent_summary_spans, Some(Vec::new()));
    assert!(run.agent_summary.is_none());
}

#[test]
fn blank_text_is_rejected() {
    for text in ["", "   ", "\n\t "] {
        let (run, result) = submit(vec![span(text, &json!([]))]);
        assert!(
            matches!(result, Err(ApiError::BadRequest(_))),
            "text {text:?}"
        );
        assert!(run.agent_summary_spans.is_none());
    }
}

#[test]
fn flow_id_must_be_the_runs_flow() {
    let other_flow = span_with_flow("phrase", Some("flow-2"), &json!([]));
    let (run, result) = submit(vec![other_flow]);
    assert!(matches!(result, Err(ApiError::BadRequest(_))));
    assert!(run.agent_summary_spans.is_none());

    let run_flow = span_with_flow("phrase", Some("flow-1"), &json!([]));
    let whole_run = span_with_flow("phrase", None, &json!([]));
    let (_, result) = submit(vec![run_flow, whole_run]);
    result.expect("run flow and whole-run spans apply");
}
