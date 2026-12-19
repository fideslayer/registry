use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
    Router,
};
use tower::ServiceExt;

use super::*;

const KEY: &str = "signed-url-http-test-key-0123456789abcdef";
const SYSTEM_A: &str = "00000000-0000-0000-0000-00000000000a";
const SYSTEM_B: &str = "00000000-0000-0000-0000-00000000000b";

/// Returns the link path for `workspace` and an encoded artifact, signed with `key` until `expires_at`.
fn link(key: &str, workspace: &str, artifact: &str, expires_at: u64) -> String {
    let decoded = artifact.replace("%2F", "/");
    let signature = sign(key, workspace, &decoded, expires_at);
    format!("/api/v1/workspaces/{workspace}/artifacts/{artifact}?exp={expires_at}&sig={signature}")
}

/// Sends a GET request to `uri`.
async fn get(app: &Router, uri: &str) -> axum::response::Response {
    app.clone()
        .oneshot(
            Request::builder()
                .uri(uri)
                .body(Body::empty())
                .expect("request built"),
        )
        .await
        .expect("router responded")
}

/// Returns the status of a GET request to `uri`.
async fn get_status(app: &Router, uri: &str) -> StatusCode {
    get(app, uri).await.status()
}

/// Runs `test` with the signing key set to `KEY`; temp-env restores the variable afterwards.
async fn with_signing_key(test: impl std::future::Future<Output = ()>) {
    temp_env::async_with_vars([(SIGNING_KEY_ENV, Some(KEY))], test).await;
}

/// Saves system A in `ws-1` with a run that records `run-1/trace.zip`, and system B in `ws-2`
/// with a run that records `run-2/secret.zip`. Both files exist on disk under `root`.
fn seed(state: &Arc<AppState>, root: &std::path::Path) {
    for (id, name, workspace_id) in [(SYSTEM_A, "Alpha", "ws-1"), (SYSTEM_B, "Beta", "ws-2")] {
        let system = System {
            id: id.to_string(),
            name: name.to_string(),
            workspace_id: workspace_id.to_string(),
            pr_gate_approval: PrGateApproval::default(),
            approval_scope: ApprovalScope::default(),
            pr_gate_enforcement: true,
        };
        save_system_for_test(state, &system).expect("system saved");
    }
    let mut runs = Vec::new();
    for (run_id, flow_id, system_id, file, url) in [
        (
            "run-1",
            "flow-1",
            SYSTEM_A,
            "run-1/trace.zip",
            "/artifacts/run-1/trace.zip",
        ),
        (
            "run-2",
            "flow-2",
            SYSTEM_B,
            "run-2/secret.zip",
            "/artifacts/run-2/secret.zip",
        ),
    ] {
        let path = root.join(file);
        std::fs::create_dir_all(path.parent().expect("artifact parent")).expect("dir created");
        std::fs::write(&path, b"zip").expect("artifact written");
        let mut stored = stored_run_for_test();
        stored.run.id = run_id.to_string();
        stored.run.flow_id = flow_id.to_string();
        stored.manager_last_result = Some(serde_json::json!({
            "container": { "artifacts": [{ "kind": "log", "name": run_id, "path": path, "url": url }] }
        }));
        let mut flow = flow_for_test();
        flow.id = flow_id.to_string();
        flow.system_id = Some(system_id.to_string());
        runs.push((flow, stored));
    }
    state
        .with_db(|db| {
            for (flow, stored) in &runs {
                save_flow_for_test(db, flow)?;
                save_run_for_test(db, stored)?;
            }
            Ok(())
        })
        .expect("runs seeded");
}

#[tokio::test(flavor = "multi_thread")]
async fn signed_link_serves_only_its_recorded_artifact_and_expires() {
    with_signing_key(serves_only_recorded_artifact_and_expires()).await;
}

async fn serves_only_recorded_artifact_and_expires() {
    let root = std::env::temp_dir().join(format!("fideslayer-signed-url-{}", std::process::id()));
    let state = tokio::task::block_in_place(|| AppState::new(test_settings(root.clone())))
        .expect("app state created");
    let state = Arc::new(state);
    seed(&state, &root);
    let app = crate::modules::api::routes::router::build_router(Arc::clone(&state));

    let expires_at = now_secs() + SIGNED_URL_TTL_SECS;
    let valid = link(KEY, "ws-1", "run-1%2Ftrace.zip", expires_at);
    let served = get(&app, &valid).await;
    assert_eq!(served.status(), StatusCode::OK);
    assert_eq!(served.headers()["cache-control"], "no-store");

    let tampered = valid.replace("sig=", "sig=0");
    let refused = get(&app, &tampered).await;
    assert_eq!(refused.status(), StatusCode::FORBIDDEN);
    assert_eq!(refused.headers()["cache-control"], "no-store");

    let expired = link(KEY, "ws-1", "run-1%2Ftrace.zip", now_secs() - 1);
    assert_eq!(get_status(&app, &expired).await, StatusCode::FORBIDDEN);

    let unrecorded = link(KEY, "ws-1", "run-1%2Fother.zip", expires_at);
    assert_eq!(get_status(&app, &unrecorded).await, StatusCode::FORBIDDEN);

    let without_key =
        temp_env::async_with_vars([(SIGNING_KEY_ENV, None::<&str>)], get_status(&app, &valid))
            .await;
    assert_eq!(without_key, StatusCode::FORBIDDEN);

    std::thread::spawn(move || {
        drop(app);
        drop(state);
    })
    .join()
    .expect("state dropped outside Tokio runtime");
    std::fs::remove_dir_all(root).expect("test root removed");
}

#[tokio::test(flavor = "multi_thread")]
async fn artifact_of_another_workspace_is_not_reachable_from_this_workspace() {
    with_signing_key(other_workspace_artifact_is_not_reachable()).await;
}

async fn other_workspace_artifact_is_not_reachable() {
    let root = std::env::temp_dir().join(format!("fideslayer-signed-scope-{}", std::process::id()));
    let state = tokio::task::block_in_place(|| AppState::new(test_settings(root.clone())))
        .expect("app state created");
    let state = Arc::new(state);
    seed(&state, &root);
    let app = crate::modules::api::routes::router::build_router(Arc::clone(&state));

    // The lookup behind POST .../signed-url: ws-1 cannot resolve the ws-2 artifact.
    assert!(matches!(
        workspace_artifact_file(&state, "ws-1", "run-2/secret.zip"),
        Err(ApiError::Forbidden)
    ));
    assert!(workspace_artifact_file(&state, "ws-2", "run-2/secret.zip").is_ok());

    // A link that names ws-1 cannot read the ws-2 artifact, even when correctly signed.
    let expires_at = now_secs() + SIGNED_URL_TTL_SECS;
    let for_ws1 = link(KEY, "ws-1", "run-2%2Fsecret.zip", expires_at);
    assert_eq!(get_status(&app, &for_ws1).await, StatusCode::FORBIDDEN);
    let for_ws2 = link(KEY, "ws-2", "run-2%2Fsecret.zip", expires_at);
    assert_eq!(get_status(&app, &for_ws2).await, StatusCode::OK);

    std::thread::spawn(move || {
        drop(app);
        drop(state);
    })
    .join()
    .expect("state dropped outside Tokio runtime");
    std::fs::remove_dir_all(root).expect("test root removed");
}
