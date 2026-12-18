use super::*;
use std::path::PathBuf;

pub(super) const SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000001";
pub(super) const MARKETING_SYSTEM_ID: &str = SYSTEM_ID;
pub(super) const BILLING_SYSTEM_ID: &str = "00000000-0000-0000-0000-000000000002";

pub(super) fn member_test_root() -> PathBuf {
    std::env::temp_dir().join(format!("fideslayer-system-members-{}", std::process::id()))
}

pub(super) fn seed_system(db: &mut postgres::Client, system_id: &str, name: &str) {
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

pub(super) fn member_test_settings(artifacts_dir: PathBuf, auth_service_url: String) -> Settings {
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
        web_app_url: None,
    }
}
