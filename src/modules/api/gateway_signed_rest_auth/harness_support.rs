/// Auth Service mock exposing only the new service-authenticated membership/action
/// check, requiring the Registry-only service key and returning `allow` when the
/// subject/workspace pair the caller sends matches what this test expects.
fn service_action_route(
    expected_subject: &'static str,
    expected_workspace: &'static str,
    allow_if_matched: bool,
) -> Router {
    Router::new().route(
        "/v1/service/workspace-actions/check",
        post(
            move |headers: HeaderMap, Json(body): Json<serde_json::Value>| async move {
                if headers
                    .get("x-auth-service-key")
                    .and_then(|value| value.to_str().ok())
                    != Some(SERVICE_KEY)
                {
                    return (
                        StatusCode::UNAUTHORIZED,
                        Json(serde_json::json!({"allow": false})),
                    );
                }
                let matched = body["subject_id"] == expected_subject
                    && body["workspace_id"] == expected_workspace;
                (
                    StatusCode::OK,
                    Json(serde_json::json!({ "allow": allow_if_matched && matched })),
                )
            },
        ),
    )
}

async fn spawn_auth_mock(router: Router) -> (std::net::SocketAddr, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("auth listener");
    let address = listener.local_addr().expect("auth address");
    let server = tokio::spawn(async move {
        axum::serve(listener, router).await.expect("auth service");
    });
    (address, server)
}

fn gateway_test_settings(artifacts_dir: std::path::PathBuf, auth_service_url: String) -> Settings {
    let mut settings = workspace_export_test_settings(artifacts_dir, auth_service_url);
    settings.mcp_gateway_context_secret = Some(GATEWAY_SECRET.to_string());
    settings.mcp_api_key = Some("gateway-api-key".to_string());
    settings.user_management.auth_service_api_key = SERVICE_KEY.to_string();
    settings
}

fn state_for(auth_address: std::net::SocketAddr, test_name: &str) -> Arc<AppState> {
    let root = std::env::temp_dir().join(format!(
        "fideslayer-gateway-rest-auth-{test_name}-{}",
        std::process::id()
    ));
    Arc::new(
        tokio::task::block_in_place(|| {
            AppState::new(gateway_test_settings(
                root.join("artifacts"),
                format!("http://{auth_address}"),
            ))
        })
        .expect("registry state"),
    )
}

fn drop_state(state: Arc<AppState>) {
    std::thread::spawn(move || drop(state))
        .join()
        .expect("app state dropped outside Tokio runtime");
}

/// Builds gateway-secret-bearing settings with a deliberately wrong Auth Service
/// service credential, to prove a valid signature alone cannot compensate for it.
fn state_with_wrong_service_key(test_name: &str, auth_address: std::net::SocketAddr) -> Arc<AppState> {
    let root = std::env::temp_dir().join(format!(
        "fideslayer-gateway-rest-auth-{test_name}-{}",
        std::process::id()
    ));
    let mut settings =
        gateway_test_settings(root.join("artifacts"), format!("http://{auth_address}"));
    settings.user_management.auth_service_api_key = "wrong-service-key".to_string();
    Arc::new(tokio::task::block_in_place(|| AppState::new(settings)).expect("registry state"))
}
