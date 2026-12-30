use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
};
use tower::ServiceExt;

use super::artifact_app_support::{status, with_app, with_configured_app};
use super::artifact_gateway_support::gateway_headers;

#[tokio::test(flavor = "multi_thread")]
async fn gateway_context_reads_only_its_own_workspace() {
    with_app("gateway", |app| async move {
        let path = "run-1%2Ftrace.zip";
        let own = status(&app, path, gateway_headers("ws-1")).await;
        assert_eq!(own, StatusCode::OK);
        let other = status(&app, path, gateway_headers("ws-2")).await;
        assert_eq!(other, StatusCode::NOT_FOUND);
        let mut without_key = gateway_headers("ws-1");
        without_key.remove("x-mcp-api-key");
        assert_eq!(
            status(&app, path, without_key).await,
            StatusCode::UNAUTHORIZED
        );
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn gateway_header_without_a_configured_key_is_refused_without_config_text() {
    with_configured_app(
        "nokey",
        |settings| settings.mcp_api_key = None,
        |app| async move {
            let mut request = Request::builder()
                .uri("/artifacts/run-1%2Ftrace.zip")
                .body(Body::empty())
                .expect("request built");
            *request.headers_mut() = gateway_headers("ws-1");
            let response = app.oneshot(request).await.expect("response");
            let status = response.status();
            let body = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("body read");
            assert!(!status.is_success(), "{status}");
            assert!(!String::from_utf8_lossy(&body).contains("MCP API key"));
        },
    )
    .await;
}
