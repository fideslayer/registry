use super::{starter_mermaid_flowchart, validate_mermaid_flowchart};
use crate::modules::api::service::ApiError;

#[test]
fn validates_and_normalizes_a_flowchart_source() {
    let source = "\r\n flowchart LR\r\n    Start --> Checkout!\r\n";

    let normalized = validate_mermaid_flowchart(source).expect("valid flowchart");

    assert_eq!(normalized, "flowchart LR\n    Start --> Checkout!");
}

#[test]
fn rejects_sources_outside_the_safe_flowchart_contract() {
    for source in [
        "   ",
        "sequenceDiagram\nAlice->>Bob: hello",
        "%%{init: {}}%%\nflowchart TD\nA-->B",
        "flowchart TD\nclick A href \"https://example.com\"",
        "flowchart TD\nA[<b>unsafe</b>] --> B",
        "flowchart TD\nA[&#60;unsafe&#62;] --> B",
        "flowchart TD\nA\u{0007} --> B",
    ] {
        let error = validate_mermaid_flowchart(source).expect_err("unsafe source must be rejected");
        assert!(matches!(error, ApiError::BadRequest(_)));
        assert_eq!(error.to_string(), "bad request: invalid Mermaid flowchart");
    }
}

#[test]
fn rejects_oversized_source() {
    let source = format!("flowchart TD\n{}", "A".repeat(20 * 1024));

    let error = validate_mermaid_flowchart(&source).expect_err("oversized source must be rejected");

    assert_eq!(error.to_string(), "bad request: invalid Mermaid flowchart");
}

#[test]
fn starter_flowchart_escapes_the_flow_name() {
    let starter = starter_mermaid_flowchart("Checkout [unsafe]\nnext");

    assert_eq!(
        starter,
        "flowchart TD\n    Start --> Flow[\"Checkout [unsafe] next\"] --> Complete"
    );
}
