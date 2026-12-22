use super::validate_mermaid_flowchart;
use crate::modules::api::service::ApiError;

#[test]
fn validates_a_merman_flowchart_source() {
    let source = "flowchart LR\n    Start --> Checkout";

    let normalized = validate_mermaid_flowchart(source).expect("valid flowchart");

    assert_eq!(normalized, source);
}

#[test]
fn rejects_non_flowchart_mermaid_source() {
    let error = validate_mermaid_flowchart("sequenceDiagram\nAlice->>Bob: hello")
        .expect_err("Flow only accepts flowcharts");

    assert!(matches!(error, ApiError::BadRequest(_)));
}

#[test]
fn rejects_oversized_source() {
    let source = format!("flowchart TD\n{}", "A".repeat(20 * 1024));

    let error = validate_mermaid_flowchart(&source).expect_err("oversized source must be rejected");

    assert_eq!(error.to_string(), "bad request: invalid Mermaid flowchart");
}
