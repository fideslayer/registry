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
        web_app_url: None,
    };

    assert!(validate_mcp_settings(&settings).is_err());
    settings.mcp_api_key = Some("secret".to_string());
    assert!(validate_mcp_settings(&settings).is_ok());
    settings.mcp_require_auth = true;
    assert!(validate_mcp_settings(&settings).is_err());
    settings.mcp_gateway_context_secret = Some("gateway-secret".to_string());
    assert!(validate_mcp_settings(&settings).is_ok());
}
