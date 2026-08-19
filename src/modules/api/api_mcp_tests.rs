use super::*;
use axum::http::HeaderMap;

#[test]
fn verified_gateway_context_builds_a_principal() {
    let mut headers = HeaderMap::new();
    headers.insert(
        "x-fideslayer-context-version",
        "v1".parse().expect("version"),
    );
    headers.insert(
        "x-fideslayer-context-sub",
        "user-1".parse().expect("subject"),
    );
    headers.insert(
        "x-fideslayer-context-workspace-id",
        "workspace-main".parse().expect("workspace"),
    );
    headers.insert(
        "x-fideslayer-context-issued-at",
        "1700000000".parse().expect("issued at"),
    );
    headers.insert(
        "x-fideslayer-context-nonce",
        "nonce-1".parse().expect("nonce"),
    );
    headers.insert(
        "x-fideslayer-context-signature",
        "c6e18cd1c489a77d24f50e1f590d4b71dd2b2ad5121f2ebc3dba32f992857fd7"
            .parse()
            .expect("signature"),
    );

    let principal = verify_gateway_context(&headers, "gateway-secret", 1_700_000_050)
        .expect("signed context is accepted");

    assert_eq!(principal.user_id, "user-1");
    assert_eq!(principal.workspace_id, "workspace-main");
}

#[test]
fn mcp_tool_manifest_splits_readonly_and_mutating_tools() {
    let mut settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: "data/artifacts".into(),
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: Some("test".to_string()),
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: false,
        mcp_require_auth: false,
        mcp_api_key: None,
        mcp_gateway_context_secret: None,
        user_management: UserManagementSettings::default(),
        cors_allowed_origins: Vec::new(),
    };

    let names = mcp_tool_names(&settings);

    assert!(names.contains(&"list_flows"));
    assert!(names.contains(&"get_run_status"));
    assert!(!names.contains(&"create_run_for_flow"));
    assert!(!names.contains(&"record_review_decision"));

    settings.mcp_mutating_tools_enabled = true;
    let mutating_names = mcp_tool_names(&settings);
    assert!(mutating_names.contains(&"create_run_for_flow"));
    assert!(!mutating_names.contains(&"start_run"));

    let report_tool = mcp_tools(&settings)
        .into_iter()
        .find(|tool| tool.name == "get_run_report")
        .expect("get_run_report tool");
    assert_eq!(report_tool.input_schema["type"], "object");
    assert_eq!(report_tool.input_schema["required"][0], "run_id");
}

#[test]
fn mcp_mutating_tools_fail_fast_without_auth_configuration() {
    let mut settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: "data/artifacts".into(),
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: Some("test".to_string()),
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: true,
        mcp_require_auth: false,
        mcp_api_key: None,
        mcp_gateway_context_secret: None,
        user_management: UserManagementSettings::default(),
        cors_allowed_origins: Vec::new(),
    };

    assert!(validate_mcp_settings(&settings).is_err());
    settings.mcp_api_key = Some("secret".to_string());
    assert!(validate_mcp_settings(&settings).is_ok());
    settings.mcp_require_auth = true;
    assert!(validate_mcp_settings(&settings).is_err());
    settings.mcp_gateway_context_secret = Some("gateway-secret".to_string());
    assert!(validate_mcp_settings(&settings).is_ok());
}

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
    }
}
