fn workspace_export_test_settings(
    artifacts_dir: std::path::PathBuf,
    auth_service_url: String,
) -> Settings {
    Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir,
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
            auth_service_url,
            auth_service_api_key: "registry-secret".to_string(),
        },
        cors_allowed_origins: Vec::new(),
    }
}

fn seed_workspace_export_data(state: &Arc<AppState>, system_id: &str) {
    save_system_for_test(
        state,
        &System {
            id: system_id.to_string(),
            name: "Checkout".to_string(),
            workspace_id: "workspace-main".to_string(),
            pr_gate_approval: PrGateApproval::default(),
        },
    )
    .expect("checkout system");
    save_system_for_test(
        state,
        &System {
            id: "00000000-0000-0000-0000-000000000002".to_string(),
            name: "Hidden".to_string(),
            workspace_id: "workspace-main".to_string(),
            pr_gate_approval: PrGateApproval::default(),
        },
    )
    .expect("hidden system");
    state
        .with_db(|db| {
            let system_id = uuid::Uuid::parse_str(system_id).expect("system UUID");
            save_flow_for_test(
                db,
                &Flow {
                    id: "flow-checkout".to_string(),
                    system_id: Some(system_id.to_string()),
                    name: "Checkout flow".to_string(),
                    instructions: "Complete checkout.".to_string(),
                    mermaid_flowchart: "flowchart TD\nStart --> Complete".to_string(),
                    report_ids: Vec::new(),
                    tags: crate::modules::api::tags::Tags::try_from(vec![
                        "checkout".to_string(),
                        "smoke".to_string(),
                    ])
                    .expect("export tags"),
                    created_at: "2026-01-02T00:00:00Z".to_string(),
                },
            )?;
            save_flow_for_test(
                db,
                &Flow {
                    id: "flow-account".to_string(),
                    system_id: Some(system_id.to_string()),
                    name: "Account flow".to_string(),
                    instructions: "Create an account.".to_string(),
                    mermaid_flowchart: String::new(),
                    report_ids: Vec::new(),
                    tags: crate::modules::api::tags::Tags::default(),
                    created_at: "2026-01-01T00:00:00Z".to_string(),
                },
            )?;
            save_environment_settings_for_test(
                db,
                &EnvironmentSettings {
                    environments: vec![DeploymentEnvironment {
                        reference: EnvironmentRef::parse(system_id, "staging")
                            .expect("staging environment reference"),
                        system_name: Some("Checkout".to_string()),
                        prompt: "Use staging checkout.".to_string(),
                    }],
                },
            )
        })
        .expect("seed export data");
 }
