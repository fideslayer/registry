#[test]
fn stored_members_authorize_system_actions_by_user_and_system() {
    let mut db = test_database();
    run_migrations_for_test(&mut db).expect("schema migration");
    seed_system(&mut db, MARKETING_SYSTEM_ID, "Marketing");
    seed_system(&mut db, BILLING_SYSTEM_ID, "Billing");
    save_system_member_for_test(
        &mut db,
        &SystemMember {
            system_id: MARKETING_SYSTEM_ID.to_string(),
            user_id: "owner".to_string(),
            role: SystemMemberRole::Owner,
        },
    )
    .expect("save owner");
    save_system_member_for_test(
        &mut db,
        &SystemMember {
            system_id: MARKETING_SYSTEM_ID.to_string(),
            user_id: "viewer".to_string(),
            role: SystemMemberRole::Viewer,
        },
    )
    .expect("save viewer");

    assert!(authorize_system_member_for_test(
        &mut db,
        MARKETING_SYSTEM_ID,
        "owner",
        SystemAction::ManageAccess
    )
    .expect("owner authorized"));
    assert!(!authorize_system_member_for_test(
        &mut db,
        MARKETING_SYSTEM_ID,
        "viewer",
        SystemAction::TriggerRun
    )
    .expect("viewer denied"));
    assert!(!authorize_system_member_for_test(
        &mut db,
        BILLING_SYSTEM_ID,
        "owner",
        SystemAction::ViewSystem
    )
    .expect("cross-system denied"));
    assert!(!authorize_system_member_for_test(
        &mut db,
        MARKETING_SYSTEM_ID,
        "stranger",
        SystemAction::ViewSystem
    )
    .expect("stranger denied"));
}

fn seed_system(db: &mut postgres::Client, system_id: &str, name: &str) {
    let system_id = uuid::Uuid::parse_str(system_id).expect("system UUID");
    db.execute(
        "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
        &[
            &system_id,
            &name,
            &"workspace-main",
            &"2026-01-01T00:00:00Z",
        ],
    )
    .expect("seed system");
}

fn member_test_settings(artifacts_dir: PathBuf, auth_service_url: String) -> Settings {
    Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir,
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: Some("test".to_string()),
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: false,
        mcp_require_auth: false,
        mcp_api_key: None,
        mcp_gateway_context_secret: None,
        user_management: UserManagementSettings {
            auth_service_url,
            auth_service_api_key: "registry-secret".to_string(),
        },
        cors_allowed_origins: Vec::new(),
    }
}

#[path = "../api_system_members_endpoint_tests.rs"]
mod endpoint_tests;
