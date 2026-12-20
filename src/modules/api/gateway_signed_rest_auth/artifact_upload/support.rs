use axum::body::Body;
use base64::{engine::general_purpose::STANDARD, Engine};
use tower::ServiceExt;

// Real check: a ready local_agent Run takes a PNG upload over the router, and the bytes come back
// through evidence (artifacts, artifact_summary, artifact_manifest) and the returned url.

/// Bytes that stand in for a screenshot; the upload stores them as sent.
const UPLOAD_PNG: &[u8] = b"\x89PNG\r\n\x1a\nreal-check";

/// Sends one request through the router and returns the status with the body bytes.
async fn send_request(app: &Router, request: axum::http::Request<Body>) -> (StatusCode, Vec<u8>) {
    let response = app.clone().oneshot(request).await.expect("router responded");
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.expect("body read");
    (status, body.to_vec())
}

/// Builds a request for the gateway-owned workspace, signed with a fresh `nonce`.
fn gateway_request(method: &str, uri: &str, nonce: &str, body: Body) -> axum::http::Request<Body> {
    let mut request = axum::http::Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(body)
        .expect("request built");
    for (name, value) in &signed_gateway_headers(GATEWAY_SECRET, "gw-user-1", "workspace-main", now(), nonce) {
        request.headers_mut().append(name.clone(), value.clone());
    }
    request
}

/// Seeds a ready `local_agent` Run, uploads one PNG through the router and returns the app and its url.
async fn upload_real_png(name: &str) -> (Router, Arc<AppState>, tokio::task::JoinHandle<()>, String) {
    let (auth_address, auth_mock) =
        spawn_auth_mock(service_action_route("gw-user-1", "workspace-main", true)).await;
    let state = state_for(auth_address, name);
    seed_workspace_export_data(&state, "00000000-0000-0000-0000-000000000001");
    let mut stored = stored_run_for_test();
    stored.run.flow_id = "flow-checkout".to_string();
    stored.run.execution_target = Some(RunExecutionTarget::LocalAgent);
    stored.run.status = RunStatus::Ready;
    state.with_db(|db| save_run_for_test(db, &stored)).expect("run saved");
    let app = crate::modules::api::routes::router::build_router(Arc::clone(&state));
    let body = serde_json::json!({
        "kind": "screenshot",
        "name": "home",
        "content_type": "image/png",
        "data_base64": STANDARD.encode(UPLOAD_PNG),
    });
    let (status, bytes) = send_request(
        &app,
        gateway_request("POST", "/api/v1/runs/run-1/artifacts", "upload-post", Body::from(body.to_string())),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&bytes));
    let uploaded: serde_json::Value = serde_json::from_slice(&bytes).expect("upload json");
    assert_eq!(uploaded["size_bytes"], UPLOAD_PNG.len());
    let url = uploaded["url"].as_str().expect("upload url").to_string();
    (app, state, auth_mock, url)
}
