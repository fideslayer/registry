use super::*;

#[test]
fn merge_from_manager_persists_structured_report_answers() {
    let mut stored = stored_run_for_test();
    let status = serde_json::json!({
        "ok": true,
        "current": null,
        "last_result": null,
        "agent_report": {
            "score": 0.91,
            "summary": "Checkout reached payment.",
            "answers": {
                "reaches_payment": {
                    "value": true,
                    "confidence": 0.91,
                    "evidence_refs": ["screenshot:payment"]
                }
            },
            "reported_at": "2026-07-26T00:00:00Z"
        },
        "langsmith": null
    });
    merge_from_manager(&mut stored, &status);
    assert_eq!(stored.run.agent_result, Some(0.91));
    assert_eq!(stored.run.confidence, Some(0.91));
    assert_eq!(
        stored.run.report_answers.unwrap()["reaches_payment"]["value"],
        true
    );
}

#[test]
fn merge_from_manager_prefers_agent_summary_over_runtime_container_report() {
    let mut stored = stored_run_for_test();
    let status = serde_json::json!({
        "ok": true,
        "current": null,
        "last_result": {
            "final_reason": "completed",
            "container": {
                "name": "fideslayer-run-1",
                "image": "fideslayer-agent:create-run-feedback",
                "status": "exited",
                "running": false,
                "command_line": "fideslayer-agent:create-run-feedback",
                "exit_code": 0
            }
        },
        "agent_report": {
            "score": 0.84,
            "summary": "Checkout reached payment with screenshot evidence.",
            "answers": {
                "reaches_payment": {
                    "value": true,
                    "confidence": 0.84,
                    "evidence_refs": ["screenshot:checkout-smoke"]
                }
            },
            "reported_at": "2026-07-26T00:00:00Z"
        },
        "langsmith": null
    });
    merge_from_manager(&mut stored, &status);
    assert_eq!(
        stored.run.report.as_deref(),
        Some("Checkout reached payment with screenshot evidence.")
    );
    assert!(!stored
        .run
        .report
        .unwrap()
        .contains("container fideslayer-run-1"));
}

#[test]
fn merge_from_manager_persists_langsmith_info_from_server_status() {
    let mut stored = stored_run_for_test();
    let status = serde_json::json!({
            "ok": true,
            "current": null,
            "last_result": null,
            "agent_report": null,
            "langsmith": { "enabled": true, "project": "fideslayer-e2e", "url": "https://smith.langchain.com/" }
    });
    merge_from_manager(&mut stored, &status);
    assert_eq!(
        stored.manager_langsmith.as_ref().unwrap()["project"],
        "fideslayer-e2e"
    );
    assert!(!serde_json::to_string(&stored.manager_langsmith)
        .unwrap()
        .contains("API_KEY"));
}
