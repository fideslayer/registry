use super::*;

#[test]
fn stored_run_deserializes_every_review_decision() {
    for (value, decision) in [
        ("pass", ReviewDecision::Pass),
        ("block", ReviewDecision::Block),
        ("exception", ReviewDecision::Exception),
    ] {
        let stored: StoredRun = serde_json::from_value(serde_json::json!({
            "id": "run-1", "flow_id": "flow-1", "status": "blocked", "confidence": null,
            "agent_result": null, "agent_summary": null, "report": "Checkout failed before payment.",
            "blocked_bucket": "product_bug", "review_decision": value,
            "review_note": "Do not ship checkout regression.", "created_at": "2026-07-26T00:00:00Z",
            "finished_at": null, "reviewed_at": "2026-07-26T01:00:00Z", "manager_current": null,
            "manager_last_result": null, "manager_langsmith": null
        }))
        .expect("stored run should deserialize a documented review decision");
        assert_eq!(stored.run.review_decision, Some(decision));
    }
}
