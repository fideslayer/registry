use super::*;
include!("../api_workspace_export_test_support.rs");

async fn server(router: Router) -> (String, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("listener");
    let address = listener.local_addr().expect("address");
    let task = tokio::spawn(async move { axum::serve(listener, router).await.expect("server"); });
    (format!("http://{address}"), task)
}

async fn setup() -> (Arc<AppState>, String, Vec<tokio::task::JoinHandle<()>>) {
    let (auth, auth_task) = server(Router::new().route("/v1/workspaces/workspace-main",
        get(|| async { Json(serde_json::json!({"id": "workspace-main"})) }))
        .route("/v1/authorize", axum::routing::post(|| async { Json(serde_json::json!({"allow": true})) }))).await;
    let state = Arc::new(tokio::task::block_in_place(|| AppState::new(
        workspace_export_test_settings(std::env::temp_dir().join(uuid::Uuid::new_v4().to_string()), auth)
    )).expect("state"));
    seed_workspace_export_data(&state, "00000000-0000-0000-0000-000000000001");
    let (url, task) = server(crate::modules::api::routes::router::build_router(Arc::clone(&state))).await;
    (state, url, vec![auth_task, task])
}

fn oversized(state: &AppState) -> serde_json::Value {
    let mut flow = state.with_db(load_flows_for_test).expect("flows").into_iter()
        .find(|flow| flow.id == "flow-checkout").expect("flow");
    flow.instructions = "line\n".repeat(21);
    state.with_db(|db| save_flow_for_test(db, &flow)).expect("legacy flow");
    serde_json::json!({"version": "2.0.0", "systems": [{"name": "Checkout", "flows": [{
        "name": flow.name, "instructions": flow.instructions, "mermaid_flowchart": flow.mermaid_flowchart
    }], "environments": {}}]})
}

async fn post(url: &str, suffix: &str, document: &serde_json::Value) -> (reqwest::StatusCode, serde_json::Value) {
    let response = reqwest::Client::new().post(format!("{url}/api/v1/workspaces/workspace-main/import{suffix}"))
        .bearer_auth("caller-token").json(document).send().await.expect("HTTP response");
    let status = response.status();
    (status, response.json().await.expect("JSON response"))
}

fn finish(state: Arc<AppState>, tasks: Vec<tokio::task::JoinHandle<()>>) {
    for task in tasks { task.abort(); }
    std::thread::spawn(move || drop(state)).join().expect("drop state");
}
