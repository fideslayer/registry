use super::*;

#[tokio::test(flavor = "multi_thread")]
#[expect(
    clippy::items_after_statements,
    reason = "test-local mock handlers keep request capture state in the enclosing test"
)]
#[expect(
    clippy::too_many_lines,
    reason = "test-local mock servers and proxy assertions are intentionally co-located"
)]
async fn list_workspaces_proxies_auth_service_workspaces_without_exposing_service_key() {
    use axum::{http::HeaderMap, routing::get, Json, Router};
    use std::sync::{Arc, Mutex};

    let forwarded_headers = Arc::new(Mutex::new(None));
    let recorded_headers = Arc::clone(&forwarded_headers);
    async fn verify(_: HeaderMap) -> Json<serde_json::Value> {
        Json(serde_json::json!({
            "user_id": "internal-ofek", "auth0_sub": "auth0|ofek", "email": null,
            "email_verified": true, "workspace_ids": []
        }))
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("auth listener");
    let address = listener.local_addr().expect("auth address");
    let auth_server = tokio::spawn(async move {
        axum::serve(
            listener,
            Router::new()
                .route("/v1/verify", axum::routing::post(verify))
                .route(
                    "/v1/workspaces",
                    get(move |headers: HeaderMap| {
                        let recorded_headers = Arc::clone(&recorded_headers);
                        async move {
                            *recorded_headers.lock().expect("headers lock") = Some(headers);
                            Json(serde_json::json!([
                                {"id": "workspace-main", "name": "Main"}
                            ]))
                        }
                    }),
                ),
        )
        .await
        .expect("auth service");
    });
    let root = std::env::temp_dir().join(format!("fideslayer-workspaces-{}", std::process::id()));
    let settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: root.join("artifacts"),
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
            auth_service_url: format!("http://{address}"),
            auth_service_api_key: "registry-secret".to_string(),
        },
        cors_allowed_origins: Vec::new(),
    };
    let state =
        Arc::new(tokio::task::block_in_place(|| AppState::new(settings)).expect("registry state"));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("registry listener");
    let registry_address = listener.local_addr().expect("registry address");
    let registry_server = tokio::spawn(async move {
        axum::serve(
            listener,
            crate::modules::api::routes::router::build_router(state),
        )
        .await
        .expect("registry service");
    });

    let response = reqwest::Client::new()
        .get(format!("http://{registry_address}/api/v1/workspaces"))
        .bearer_auth("caller-token")
        .send()
        .await
        .expect("workspace response");

    assert_eq!(response.status(), reqwest::StatusCode::OK);
    assert!(response.headers().get("x-auth-service-key").is_none());
    assert_eq!(
        response
            .json::<serde_json::Value>()
            .await
            .expect("workspace JSON"),
        serde_json::json!([{"id": "workspace-main", "name": "Main"}])
    );
    let headers = forwarded_headers
        .lock()
        .expect("headers lock")
        .take()
        .expect("workspace request");
    assert_eq!(
        headers
            .get("authorization")
            .and_then(|value| value.to_str().ok()),
        Some("Bearer caller-token")
    );
    assert_eq!(
        headers
            .get("x-auth-service-key")
            .and_then(|value| value.to_str().ok()),
        Some("registry-secret")
    );
    assert!(headers.get("x-auth-service-key").is_some());

    registry_server.abort();
    auth_server.abort();
}
