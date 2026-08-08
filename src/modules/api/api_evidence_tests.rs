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
fn adapter_status_snapshot_normalizes_kubernetes_manager_status() {
    let mut stored = stored_run_for_test();
    stored.manager_current = Some(serde_json::json!({
        "running": true,
        "kubernetes": {
            "adapter_status": "available",
            "namespace": "staging",
            "job_name": "fideslayer-run-run-done",
            "job_status": "running",
            "pod_status_summary": "1/1 running",
            "artifact_status": "uploaded",
            "last_transition_at": "2026-07-28T09:00:00Z",
            "reason": "JobRunning",
            "message": "Kubernetes Job is running",
            "diagnostic_refs": ["k8s:event/fideslayer-run-run-done"]
        }
    }));

    let snapshot = adapter_status_snapshot(&stored);

    assert_eq!(snapshot.adapter_status, AdapterHealth::Available);
    assert_eq!(snapshot.namespace.as_deref(), Some("staging"));
    assert_eq!(
        snapshot.job_name.as_deref(),
        Some("fideslayer-run-run-done")
    );
    assert_eq!(snapshot.job_status, AdapterJobStatus::Running);
    assert_eq!(snapshot.artifact_status, AdapterArtifactStatus::Available);
    assert_eq!(
        snapshot.diagnostic_refs,
        vec!["k8s:event/fideslayer-run-run-done"]
    );
}

#[test]
fn adapter_status_snapshot_makes_unknown_kubernetes_state_explicit() {
    let stored = stored_run_for_test();

    let snapshot = adapter_status_snapshot(&stored);

    assert_eq!(snapshot.adapter_status, AdapterHealth::Unavailable);
    assert_eq!(snapshot.job_status, AdapterJobStatus::Unknown);
    assert_eq!(snapshot.artifact_status, AdapterArtifactStatus::Missing);
    assert_eq!(
        snapshot.reason.as_deref(),
        Some("kubernetes_status_unavailable")
    );
}

#[test]
fn adapter_status_snapshot_marks_legacy_container_snapshot_not_applicable() {
    let mut stored = stored_run_for_test();
    stored.manager_last_result = Some(serde_json::json!({
        "final_reason": "completed",
        "container": {
            "exit_code": 0,
            "artifacts": [{"name": "checkout.png"}]
        }
    }));

    let snapshot = adapter_status_snapshot(&stored);

    assert_eq!(snapshot.adapter_status, AdapterHealth::NotApplicable);
    assert_eq!(snapshot.job_status, AdapterJobStatus::NotApplicable);
    assert_eq!(snapshot.artifact_status, AdapterArtifactStatus::Available);
    assert_eq!(snapshot.reason.as_deref(), Some("legacy_runtime_snapshot"));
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
