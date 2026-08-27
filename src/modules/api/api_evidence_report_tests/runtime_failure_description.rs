use super::*;

#[test]
fn describe_report_includes_runtime_failure_and_trace_absence_reason() {
    let result = serde_json::json!({
        "final_reason": "agent_failed",
        "failure": {
            "category": "provider_auth",
            "reason": "OpenAI auth failed: invalid_api_key",
            "browser_trace_reason": "No Playwright trace was produced because browser tracing tools never ran.",
            "evidence": "OpenAI API error (401): Incorrect API key provided: [redacted] invalid_api_key"
        },
        "container": { "name": "fideslayer-run-1", "image": "agent", "status": "exited", "running": false, "exit_code": 0, "command_line": "agent" }
    });

    let report = describe_report(None, Some(&result)).expect("report should be described");

    assert!(report.contains("failure: OpenAI auth failed: invalid_api_key"));
    assert!(report.contains("No Playwright trace was produced"));
    assert!(!report.contains("sk-"));
}
