use super::*;
use crate::modules::api::service::{
    evidence_requirements_store::replace_requirements, EvidenceKind, EvidenceRequirement,
};

/// Needs `TEST_DATABASE_URL`; a stored requirement makes the submit fail and keeps the Run ready.
#[test]
fn stored_requirement_rejects_submit_and_leaves_run_ready() {
    let state = AppState::new(Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: std::env::temp_dir().join(format!("run-evidence-{}", std::process::id())),
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: None,
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: false,
        mcp_require_auth: false,
        mcp_api_key: None,
        mcp_gateway_context_secret: None,
        user_management: UserManagementSettings {
            auth_service_url: "http://127.0.0.1:1".to_string(),
            auth_service_api_key: "unused".to_string(),
        },
        cors_allowed_origins: Vec::new(),
        web_app_url: None,
    })
    .expect("state");
    let mut run = local_agent_run();
    run.id = format!("run-{}", uuid::Uuid::new_v4());
    run.flow_id = format!("flow-{}", uuid::Uuid::new_v4());
    let (run_id, flow_id) = (run.id.clone(), run.flow_id.clone());
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, $3)",
                &[
                    &flow_id,
                    &format!(
                        r#"{{"id":"{flow_id}","name":"F","created_at":"2026-08-10T00:00:00Z"}}"#
                    ),
                    &"2026-08-10T00:00:00Z",
                ],
            )?;
            replace_requirements(db, &flow_id, &[need("render", EvidenceKind::Screenshot)])?;
            save_run(
                db,
                &StoredRun {
                    run,
                    manager_current: None,
                    manager_last_result: None,
                    manager_langsmith: None,
                    trace_id: None,
                    traceparent: None,
                    harness_job_id: None,
                    child_results: None,
                },
            )
        })
        .expect("seed");
    let weak = kinds("render", vec!["n1"], vec![EvidenceKind::Text]);
    let result = submit_run_result_state(&state, &run_id, result_request(vec![weak]));
    assert!(matches!(result, Err(ApiError::BadRequest(_))));
    let stored = state
        .with_db(|db| load_run(db, &run_id)?.ok_or(ApiError::NotFound))
        .unwrap();
    assert_eq!(stored.run.status, RunStatus::Ready);
    let shot = kinds("render", vec!["s1"], vec![EvidenceKind::Screenshot]);
    let done =
        submit_run_result_state(&state, &run_id, result_request(vec![shot])).expect("passes");
    assert_eq!(done.evidence_strength.as_deref(), Some("strong"));
}

fn kinds(key: &str, evidence: Vec<&str>, kinds: Vec<EvidenceKind>) -> RunStepResult {
    RunStepResult {
        evidence_kinds: kinds,
        ..step(key, StepStatus::Passed, evidence)
    }
}

fn need(key: &str, kind: EvidenceKind) -> EvidenceRequirement {
    EvidenceRequirement {
        step_key: key.to_string(),
        kind,
    }
}
