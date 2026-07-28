use super::*;

#[path = "api_evidence_report_tests.rs"]
mod report_tests;
#[path = "api_evidence_trace_tests.rs"]
mod trace_tests;

#[test]
fn langsmith_api_url_uses_versioned_api_base() {
    assert_eq!(
        langsmith_api_url(None),
        "https://api.smith.langchain.com/api/v1"
    );
    assert_eq!(
        langsmith_api_url(Some("https://api.smith.langchain.com/")),
        "https://api.smith.langchain.com/api/v1"
    );
    assert_eq!(
        langsmith_api_url(Some("https://api.smith.langchain.com/api/v1")),
        "https://api.smith.langchain.com/api/v1"
    );
}

#[test]
fn require_langsmith_api_key_errors_when_missing() {
    let result = require_langsmith_api_key(None);

    assert!(result.is_err());
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("LANGSMITH_API_KEY is required"));
}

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
    assert_eq!(
        stored.run.report_answers.unwrap()["reaches_payment"]["value"],
        true
    );
}

#[test]
fn merge_from_manager_persists_langsmith_info_from_server_status() {
    let mut stored = stored_run_for_test();

    let status = serde_json::json!({
            "ok": true,
            "current": null,
            "last_result": null,
            "agent_report": null,
            "langsmith": { "enabled": true, "project": "startup-e2e", "url": "https://smith.langchain.com/" }
    });
    merge_from_manager(&mut stored, &status);

    assert_eq!(
        stored.manager_langsmith.as_ref().unwrap()["project"],
        "startup-e2e"
    );
    assert!(!serde_json::to_string(&stored.manager_langsmith)
        .unwrap()
        .contains("API_KEY"));
}
