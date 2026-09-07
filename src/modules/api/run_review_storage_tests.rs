use super::*;

#[test]
fn stored_run_deserializes_block_review_decision() {
    let stored: StoredRun = serde_json::from_value(serde_json::json!({
        "id": "run-1", "flow_id": "flow-1", "status": "blocked", "confidence": null,
        "agent_result": null, "agent_summary": null, "report": "Checkout failed before payment.",
        "blocked_bucket": "product_bug", "review_decision": "block",
        "review_note": "Do not ship checkout regression.", "created_at": "2026-07-26T00:00:00Z",
        "finished_at": null, "reviewed_at": "2026-07-26T01:00:00Z", "manager_current": null,
        "manager_last_result": null, "manager_langsmith": null
    }))
    .unwrap();
    assert_eq!(stored.run.review_decision, Some(ReviewDecision::Block));
}
