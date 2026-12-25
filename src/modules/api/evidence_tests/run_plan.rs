use super::*;
use crate::modules::api::service::runs_lifecycle_service::runs_plan_store::save_plan;

#[test]
/// Loading the plan of a 100-area Run makes one database call and returns every area.
fn evidence_run_loads_a_large_plan_in_one_database_call() {
    let mut plan = super::super::runs_tests::plan_test_support::one_area_plan();
    let area = plan.areas[0].clone();
    plan.areas = (0..100)
        .map(|index| PlanArea {
            id: format!("area-{index}"),
            ..area.clone()
        })
        .collect();
    let state = AppState::new(Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: std::env::temp_dir().join("fideslayer-run-plan-artifacts"),
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: None,
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: true,
        mcp_require_auth: false,
        mcp_api_key: None,
        mcp_gateway_context_secret: None,
        user_management: UserManagementSettings {
            auth_service_url: "http://127.0.0.1:9".to_string(),
            auth_service_api_key: "registry-secret".to_string(),
        },
        cors_allowed_origins: Vec::new(),
        web_app_url: None,
    })
    .expect("app state created");
    save_system_for_test(
        &state,
        &System {
            id: "00000000-0000-0000-0000-000000000001".into(),
            name: "Checkout".into(),
            workspace_id: "workspace-main".into(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: true,
        },
    )
    .expect("system saved");
    {
        let mut db = state.lock_db().expect("db lock");
        save_flow_for_test(&mut db, &flow_for_test()).expect("flow saved");
        save_run_for_test(&mut db, &stored_run_for_test()).expect("run saved");
        save_plan(&mut db, "run-1", &plan, "2026-12-17T00:00:00Z").expect("plan saved");
    }
    let before = AppState::with_db_calls_on_this_thread();
    let run = EvidenceRun::load(&state, stored_run_for_test().run).expect("evidence run");
    assert_eq!(AppState::with_db_calls_on_this_thread() - before, 1);
    let json = serde_json::to_value(run).expect("serializes");
    assert_eq!(json["plan"]["areas"].as_array().map(Vec::len), Some(100));
}
