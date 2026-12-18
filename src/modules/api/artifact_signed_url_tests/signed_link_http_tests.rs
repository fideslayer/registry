use std::sync::Arc;

use axum::{
    body::Body,
    http::{Request, StatusCode},
    Router,
};
use tower::ServiceExt;

use super::*;

const KEY: &str = "signed-url-http-test-key";
const WORKSPACE: &str = "ws-1";
const ARTIFACT_PATH: &str = "run-1%2Ftrace.zip";

/// Returns the link path for `workspace` and an encoded artifact, signed with `key` until `expires_at`.
fn link(key: &str, workspace: &str, artifact: &str, expires_at: u64) -> String {
    let decoded = artifact.replace("%2F", "/");
    let signature = sign(key, workspace, &decoded, expires_at);
    format!("/api/v1/workspaces/{workspace}/artifacts/{artifact}?exp={expires_at}&sig={signature}")
}

/// Returns the status of a GET request to `uri`.
async fn get_status(app: &Router, uri: &str) -> StatusCode {
    app.clone()
        .oneshot(
            Request::builder()
                .uri(uri)
                .body(Body::empty())
                .expect("request built"),
        )
        .await
        .expect("router responded")
        .status()
}

#[tokio::test(flavor = "multi_thread")]
async fn signed_link_serves_only_its_artifact_and_workspace_and_expires() {
    std::env::set_var(SIGNING_KEY_ENV, KEY);
    let root = std::env::temp_dir().join(format!("fideslayer-signed-url-{}", std::process::id()));
    let artifact = root.join("run-1").join("trace.zip");
    std::fs::create_dir_all(artifact.parent().expect("artifact parent")).expect("dir created");
    std::fs::write(&artifact, b"zip").expect("artifact written");
    std::fs::write(root.join("run-1").join("other.zip"), b"zip").expect("other written");
    let state = tokio::task::block_in_place(|| AppState::new(test_settings(root.clone())))
        .expect("app state created");
    let app = crate::modules::api::routes::router::build_router(Arc::new(state));

    let expires_at = now_secs() + SIGNED_URL_TTL_SECS;
    let valid = link(KEY, WORKSPACE, ARTIFACT_PATH, expires_at);
    assert_eq!(get_status(&app, &valid).await, StatusCode::OK);

    let tampered = valid.replace("sig=", "sig=0");
    assert_eq!(get_status(&app, &tampered).await, StatusCode::FORBIDDEN);

    let expired = link(KEY, WORKSPACE, ARTIFACT_PATH, now_secs() - 1);
    assert_eq!(get_status(&app, &expired).await, StatusCode::FORBIDDEN);

    let other_artifact = valid.replace(ARTIFACT_PATH, "run-1%2Fother.zip");
    assert_eq!(
        get_status(&app, &other_artifact).await,
        StatusCode::FORBIDDEN
    );

    let other_workspace = valid.replace("/ws-1/", "/ws-2/");
    assert_eq!(
        get_status(&app, &other_workspace).await,
        StatusCode::FORBIDDEN
    );

    std::env::remove_var(SIGNING_KEY_ENV);
    assert_eq!(get_status(&app, &valid).await, StatusCode::FORBIDDEN);

    std::thread::spawn(move || drop(app))
        .join()
        .expect("router dropped outside Tokio runtime");
    std::fs::remove_dir_all(root).expect("test root removed");
}
