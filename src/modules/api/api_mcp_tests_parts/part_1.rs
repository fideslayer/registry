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
        web_app_url: None,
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
