use super::*;

#[test]
fn mcp_tool_manifest_splits_readonly_and_mutating_tools() {
    let settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_path: "data/test.sqlite3".into(),
        artifacts_dir: "data/artifacts".into(),
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: Some("test".to_string()),
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: false,
        mcp_require_auth: false,
        mcp_api_key: None,
        user_management: UserManagementSettings::default(),
        cors_allowed_origins: Vec::new(),
    };

    let names = mcp_tool_names(&settings);

    assert!(names.contains(&"list_flows"));
    assert!(names.contains(&"get_run_status"));
    assert!(!names.contains(&"start_run"));
    assert!(!names.contains(&"record_review_decision"));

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
        database_path: "data/test.sqlite3".into(),
        artifacts_dir: "data/artifacts".into(),
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: Some("test".to_string()),
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: true,
        mcp_require_auth: false,
        mcp_api_key: None,
        user_management: UserManagementSettings::default(),
        cors_allowed_origins: Vec::new(),
    };

    assert!(validate_mcp_settings(&settings).is_err());
    settings.mcp_api_key = Some("secret".to_string());
    assert!(validate_mcp_settings(&settings).is_ok());
}
