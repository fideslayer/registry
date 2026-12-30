use std::sync::Arc;

use axum::{
    body::Body,
    http::{HeaderMap, Request, StatusCode},
    Router,
};
use tower::ServiceExt;

use super::artifact_auth_support::{start_auth_mock, AuthMock};
use super::artifact_seed_support::seed;
use super::*;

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
