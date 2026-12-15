use super::*;
use super::{
    workspace_invitation_request_assertions::assert_invitation_requests_forwarded,
    workspace_invitation_test_support::spawn_invitation_auth_service,
};

#[tokio::test(flavor = "multi_thread")]
async fn workspace_invitation_routes_proxy_owner_management_requests() {
    use axum::http::StatusCode;
    use std::sync::Arc;

    let (address, requests, auth_server) = spawn_invitation_auth_service().await;
    let root = std::env::temp_dir().join(format!("fideslayer-invitations-{}", std::process::id()));
    let settings =
        workspaces_proxy_test_settings(root.join("artifacts"), format!("http://{address}"));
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
    let client = reqwest::Client::new();
    let base = format!("http://{registry_address}/api/v1/workspaces/workspace-main/invitations");

    let list = client
        .get(&base)
        .bearer_auth("caller-token")
        .send()
        .await
        .expect("list response");
    assert_eq!(list.status(), StatusCode::OK);
    assert!(list.headers().get("x-auth-service-key").is_none());
    let create = client
        .post(&base)
        .bearer_auth("caller-token")
        .json(&serde_json::json!({"email": "owner@example.com", "role": "member"}))
        .send()
        .await
        .expect("create response");
    assert_eq!(create.status(), StatusCode::CREATED);
    let revoke = client
        .delete(format!("{base}/invite-1"))
        .bearer_auth("caller-token")
        .send()
        .await
        .expect("revoke response");
    assert_eq!(revoke.status(), StatusCode::NOT_FOUND);

    let requests = requests.lock().expect("requests lock");
    assert_invitation_requests_forwarded(&requests);
    drop(requests);

    registry_server.abort();
    auth_server.abort();
}
