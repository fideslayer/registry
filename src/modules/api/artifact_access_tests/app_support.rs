use std::sync::Arc;

use axum::{
    body::Body,
    http::{HeaderMap, Request, StatusCode},
    Router,
};
use tower::ServiceExt;

use super::artifact_auth_support::{start_auth_mock, AuthMock};
use super::*;

const SYSTEM_A: &str = "00000000-0000-0000-0000-00000000000a";

/// Saves a system in `ws-1` whose run records `run-1/trace.zip`, plus one unrecorded file.
fn seed(state: &Arc<AppState>, root: &std::path::Path) {
    let system = System {
        id: SYSTEM_A.to_string(),
        name: "Alpha".to_string(),
        workspace_id: "ws-1".to_string(),
        pr_gate_approval: PrGateApproval::default(),
        approval_scope: ApprovalScope::default(),
        pr_gate_enforcement: true,
    };
    save_system_for_test(state, &system).expect("system saved");
    std::fs::create_dir_all(root.join("run-1")).expect("dir created");
    std::fs::write(root.join("run-1/trace.zip"), b"zip").expect("artifact written");
    std::fs::write(root.join("unrecorded.zip"), b"zip").expect("artifact written");
    std::fs::write(root.join("run-upload-unowned.zip"), b"zip").expect("artifact written");
    std::fs::write(root.join("run-upload-owned.zip"), b"zip").expect("artifact written");
    let mut stored = stored_run_for_test();
    stored.manager_last_result = Some(serde_json::json!({ "container": { "artifacts": [{
        "path": root.join("run-1/trace.zip"), "url": "/artifacts/run-1/trace.zip"
    }, {
        "path": root.join("run-1/gone.zip"), "url": "/artifacts/run-1/gone.zip"
    }, {
        "path": root.join("run-upload-unowned.zip"), "url": "/artifacts/run-upload-unowned.zip"
    }] } }));
    let mut flow = flow_for_test();
    flow.system_id = Some(SYSTEM_A.to_string());
    state
        .with_db(|db| {
            save_flow_for_test(db, &flow)?;
            save_run_for_test(db, &stored)?;
            db.execute(
                "INSERT INTO run_artifacts (id, run_id, kind, name, content_type, size_bytes, path, created_at) \
                 VALUES ('upload-owned', 'run-1', 'evidence', 'owned.zip', 'application/zip', 3, \
                 'run-upload-owned.zip', '2026-08-10T00:00:00Z')",
                &[],
            )?;
            Ok(())
        })
        .expect("run seeded");
}

pub(crate) async fn status(app: &Router, path: &str, headers: HeaderMap) -> StatusCode {
    let mut request = Request::builder()
        .uri(format!("/artifacts/{path}"))
        .body(Body::empty())
        .expect("request built");
    *request.headers_mut() = headers;
    app.clone()
        .oneshot(request)
        .await
        .expect("response")
        .status()
}

/// Removes the test root when the test ends, even when an assertion fails.
struct RemoveRootOnDrop(std::path::PathBuf);

impl Drop for RemoveRootOnDrop {
    fn drop(&mut self) {
        let removed: std::io::Result<()> = std::fs::remove_dir_all(&self.0);
        drop(removed);
    }
}

/// Runs `check` against the full router with a seeded artifact and an Auth Service mock.
pub(crate) async fn with_app<F>(label: &str, check: impl FnOnce(Router) -> F)
where
    F: std::future::Future<Output = ()>,
{
    with_configured_app(label, |_| {}, check).await;
}

/// Like `with_app`, after `configure` changes the settings.
pub(crate) async fn with_configured_app<F>(
    label: &str,
    configure: impl FnOnce(&mut Settings),
    check: impl FnOnce(Router) -> F,
) where
    F: std::future::Future<Output = ()>,
{
    let root = std::env::temp_dir().join(format!(
        "fideslayer-artifact-access-{}-{label}",
        std::process::id()
    ));
    let _cleanup = RemoveRootOnDrop(root.clone());
    let auth: AuthMock = start_auth_mock().await;
    let mut settings = test_settings(root.clone());
    settings.user_management = auth.settings();
    settings.mcp_api_key = Some("gateway-api-key".to_string());
    settings.mcp_gateway_context_secret = Some("gateway-shared-secret".to_string());
    configure(&mut settings);
    let state = tokio::task::block_in_place(|| AppState::new(settings)).expect("app state");
    let state = Arc::new(state);
    seed(&state, &root);
    check(crate::modules::api::routes::router::build_router(
        Arc::clone(&state),
    ))
    .await;
    std::thread::spawn(move || drop(state))
        .join()
        .expect("state dropped outside Tokio runtime");
}
