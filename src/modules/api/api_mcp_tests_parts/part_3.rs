#[test]
fn signed_gateway_principal_requires_matching_workspace_and_membership_for_read_tools() {
    let root = std::env::temp_dir().join(format!("fideslayer-mcp-auth-{}", std::process::id()));
    let state =
        AppState::new(mcp_test_settings(root.join("artifacts"))).expect("app state created");
    let flow = flow_for_test();
    let system_id =
        uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000001").expect("system UUID");
    {
        let mut db = state.lock_db().expect("db lock");
        db.execute(
            "INSERT INTO systems (id, name, workspace_id, created_at) VALUES ($1, $2, $3, $4)",
            &[
                &system_id,
                &"Marketing",
                &"workspace-main",
                &"2026-01-01T00:00:00Z",
            ],
        )
        .expect("system saved");
        save_flow_for_test(&mut db, &flow).expect("flow saved");
        save_run_for_test(&mut db, &stored_run_for_test()).expect("run saved");
        save_system_member_for_test(
            &mut db,
            &SystemMember {
                system_id: "00000000-0000-0000-0000-000000000001".to_string(),
                user_id: "viewer".to_string(),
                role: SystemMemberRole::Viewer,
            },
        )
        .expect("member saved");
        drop(db);
    }
    let principal = GatewayPrincipal {
        user_id: "viewer".to_string(),
        workspace_id: "workspace-main".to_string(),
        channel: "ui",
        credential_type: "session",
        client: "-".to_string(),
        actor: "unverified",
    };

    for (name, args) in [
        ("list_flows", serde_json::json!({})),
        ("get_flow", serde_json::json!({ "flow_id": "flow-1" })),
        ("get_run_status", serde_json::json!({ "run_id": "run-1" })),
        ("get_run_report", serde_json::json!({ "run_id": "run-1" })),
        (
            "list_run_evidence",
            serde_json::json!({ "run_id": "run-1" }),
        ),
    ] {
        assert!(
            mcp_read_tool(&state, name, &args, Some(&principal)).is_ok(),
            "{name}"
        );
    }

    let outsider = GatewayPrincipal {
        user_id: "viewer".to_string(),
        workspace_id: "other-workspace".to_string(),
        channel: "ui",
        credential_type: "session",
        client: "-".to_string(),
        actor: "unverified",
    };
    let denied = mcp_read_tool(
        &state,
        "get_run_status",
        &serde_json::json!({ "run_id": "run-1" }),
        Some(&outsider),
    )
    .expect_err("workspace mismatch denied");
    assert_eq!(denied.code, -32000);
    std::fs::remove_dir_all(root).expect("test root removed");
}

fn mcp_test_settings(artifacts_dir: std::path::PathBuf) -> Settings {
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
        mcp_require_auth: true,
        mcp_api_key: None,
        mcp_gateway_context_secret: Some("gateway-secret".to_string()),
        user_management: UserManagementSettings::default(),
        cors_allowed_origins: Vec::new(),
        web_app_url: None,
    }
}
