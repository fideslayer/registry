use super::*;

use axum::{extract::Path, http::HeaderMap, Json};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use std::sync::Arc;

/// Signs a v1 gateway context for `workspace_id` with the test gateway secret.
fn signed_gateway_headers(workspace_id: &str) -> HeaderMap {
    let issued_at = chrono::Utc::now().timestamp().to_string();
    let payload = format!("v1\nuser-1\n{workspace_id}\n{issued_at}\nnonce-1");
    let mut mac = Hmac::<Sha256>::new_from_slice(b"gateway-secret").expect("hmac key");
    mac.update(payload.as_bytes());
    let signature = hex::encode(mac.finalize().into_bytes());
    let mut headers = HeaderMap::new();
    for (name, value) in [
        ("x-fideslayer-context-version", "v1".to_string()),
        ("x-fideslayer-context-sub", "user-1".to_string()),
        (
            "x-fideslayer-context-workspace-id",
            workspace_id.to_string(),
        ),
        ("x-fideslayer-context-issued-at", issued_at),
        ("x-fideslayer-context-nonce", "nonce-1".to_string()),
        ("x-fideslayer-context-signature", signature),
    ] {
        headers.insert(name, value.parse().expect("gateway header"));
    }
    headers
}

#[tokio::test(flavor = "multi_thread")]
async fn workspace_membership_trusts_only_the_workspace_signed_by_the_gateway() {
    let root = std::env::temp_dir().join(format!(
        "fideslayer-gateway-workspace-{}",
        std::process::id()
    ));
    let state = Arc::new(
        tokio::task::block_in_place(|| {
            AppState::new(Settings {
                bind_addr: "127.0.0.1:0".to_string(),
                database_url: test_database_url(),
                artifacts_dir: root.join("artifacts"),
                manager_base_url: "http://127.0.0.1:5790".to_string(),
                api_base_url: "http://127.0.0.1:8787".to_string(),
                langsmith_api_key: None,
                langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
                mcp_readonly_tools_enabled: true,
                mcp_mutating_tools_enabled: false,
                mcp_require_auth: true,
                mcp_api_key: None,
                mcp_gateway_context_secret: Some("gateway-secret".to_string()),
                user_management: UserManagementSettings {
                    // Unreachable on purpose: gateway requests must not call Auth Service.
                    auth_service_url: "http://127.0.0.1:9".to_string(),
                    auth_service_api_key: "registry-secret".to_string(),
                },
                cors_allowed_origins: Vec::new(),
            })
        })
        .expect("registry state"),
    );
    save_system_for_test(
        &state,
        &System {
            id: "00000000-0000-0000-0000-000000000001".to_string(),
            name: "Checkout".to_string(),
            workspace_id: "workspace-main".to_string(),
        },
    )
    .expect("checkout system");

    require_workspace_membership(
        &state,
        &signed_gateway_headers("workspace-main"),
        "workspace-main",
    )
    .await
    .expect("signed workspace is a member");
    assert!(matches!(
        require_workspace_membership(
            &state,
            &signed_gateway_headers("workspace-main"),
            "workspace-other"
        )
        .await,
        Err(ApiError::Forbidden)
    ));
    let mut tampered = signed_gateway_headers("workspace-main");
    tampered.insert(
        "x-fideslayer-context-workspace-id",
        "workspace-other".parse().expect("workspace header"),
    );
    assert!(
        require_workspace_membership(&state, &tampered, "workspace-other")
            .await
            .is_err(),
        "a tampered context must not be trusted"
    );

    let Json(export) = export_workspace(
        axum::extract::State(Arc::clone(&state)),
        Path("workspace-main".to_string()),
        signed_gateway_headers("workspace-main"),
    )
    .await
    .expect("gateway-authorized workspace export");
    let export = serde_json::to_value(export).expect("export JSON");
    assert_eq!(export["version"], 2);
    assert_eq!(export["systems"][0]["name"], "Checkout");

    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
}
