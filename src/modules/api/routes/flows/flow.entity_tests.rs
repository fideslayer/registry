#[test]
fn legacy_flow_goal_deserializes_as_the_flow_instructions() {
    let flow: super::Flow = serde_json::from_value(serde_json::json!({
        "id": "flow-1",
        "name": "Checkout",
        "goal": "Complete a purchase.",
        "mermaid_flowchart": "flowchart TD\nStart --> Complete",
        "created_at": "2026-08-17T00:00:00Z"
    }))
    .expect("legacy flow remains readable");

    assert_eq!(flow.instructions, "Complete a purchase.");
    assert_eq!(flow.mermaid_flowchart, "flowchart TD\nStart --> Complete");
}
