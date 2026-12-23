use super::*;

pub(super) fn manager_artifact_snapshot(path: &str) -> Value {
    serde_json::json!({
        "container": {
            "artifacts": [{
                "kind": "screenshot",
                "name": "home-dashboard",
                "path": path,
                "url": "/artifacts/fideslayer-run-1/screenshots/home-dashboard.png"
            }]
        }
    })
}

pub(super) fn artifact_fixture(label: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "fideslayer-artifact-serving-{}-{label}.png",
        std::process::id()
    ))
}

pub(super) fn test_settings(artifacts_dir: PathBuf) -> Settings {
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
        user_management: UserManagementSettings::default(),
        cors_allowed_origins: Vec::new(),
        web_app_url: None,
    }
}
