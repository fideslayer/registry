#[test]
fn flow_shared_types_have_nonzero_layouts() {
    assert!(std::mem::size_of::<super::Flow>() > 0);
    assert!(std::mem::size_of::<super::CreateFlowRequest>() > 0);
}

#[test]
fn legacy_flow_goal_deserializes_as_the_flow_skill() {
    let flow: super::Flow = serde_json::from_value(serde_json::json!({
        "id": "flow-1",
        "name": "Checkout",
        "goal": "Complete a purchase.",
        "created_at": "2026-08-17T00:00:00Z"
    }))
    .expect("legacy flow remains readable");

    assert_eq!(flow.skill, "Complete a purchase.");
}
