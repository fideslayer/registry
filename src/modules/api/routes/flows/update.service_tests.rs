use std::collections::BTreeMap;

use super::*;
use crate::modules::api::service::{save_validation, Validation, ValidationStatus};

#[test]
fn delete_flow_rejects_validation_references() {
    let root = std::env::temp_dir().join(format!("fideslayer-flow-delete-{}", std::process::id()));
    let state = AppState::new(crate::modules::api::service::Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: crate::modules::api::service_tests::test_database_url(),
        artifacts_dir: root.join("artifacts"),
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: None,
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: false,
        mcp_require_auth: false,
        mcp_api_key: None,
        mcp_gateway_context_secret: None,
        user_management: crate::modules::api::service::UserManagementSettings {
            auth_service_url: "http://127.0.0.1:8788".to_string(),
            auth_service_api_key: "registry-secret".to_string(),
        },
        cors_allowed_origins: Vec::new(),
    })
    .expect("state");
    let flow = Flow {
        id: "flow-1".to_string(),
        system_id: Some("system-1".to_string()),
        name: "Checkout".to_string(),
        site_url: "https://example.test".to_string(),
        environments: BTreeMap::new(),
        goal: "Verify checkout".to_string(),
        auth_hint: None,
        success_hint: None,
        report_template: None,
        agent_count: None,
        agent_roles: None,
        created_at: "2026-08-12T00:00:00Z".to_string(),
    };
    let validation = Validation {
        id: "validation-1".to_string(),
        change_context: serde_json::json!({}),
        environment_key: "staging".to_string(),
        flow_ids: vec!["flow-1".to_string()],
        run_ids: Vec::new(),
        status: ValidationStatus::Pending,
        synthesis: None,
        created_at: "2026-08-12T00:00:00Z".to_string(),
        updated_at: "2026-08-12T00:00:00Z".to_string(),
    };
    {
        let mut db = state.lock_db().expect("db");
        save_flow(&mut db, &flow).expect("flow");
        save_validation(&mut db, &validation).expect("validation");
    }

    let error = ensure_flow_is_unreferenced(&state, "flow-1")
        .expect_err("validation reference should block deletion");

    assert!(matches!(
        error,
        ApiError::BadRequest(message) if message == "flow cannot be deleted while validations still reference it"
    ));
}
