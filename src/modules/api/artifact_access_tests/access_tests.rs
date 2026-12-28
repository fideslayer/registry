use axum::{
    body::{to_bytes, Body},
    http::{HeaderMap, Request, StatusCode},
};
use tower::ServiceExt;

use super::artifact_app_support::{status, with_app, with_configured_app};
use super::artifact_gateway_support::gateway_headers;
use crate::modules::api::service_tests::auth_test_support::auth_headers;

#[tokio::test(flavor = "multi_thread")]
async fn anonymous_and_bad_sign_in_are_refused() {
    with_app("anonymous", |app| async move {
        for path in ["run-1%2Ftrace.zip", "unrecorded.zip", "missing.zip"] {
            let anonymous = status(&app, path, HeaderMap::new()).await;
            assert_eq!(anonymous, StatusCode::UNAUTHORIZED, "{path}");
            let bad = status(&app, path, auth_headers("stranger")).await;
            assert_eq!(bad, StatusCode::UNAUTHORIZED, "{path}");
        }
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn only_a_member_of_the_artifact_workspace_reads_it() {
    with_app("workspace", |app| async move {
        let path = "run-1%2Ftrace.zip";
        let own = status(&app, path, auth_headers("member-ws-1")).await;
        assert_eq!(own, StatusCode::OK);
        let other = status(&app, path, auth_headers("member-ws-2")).await;
        assert_eq!(other, StatusCode::NOT_FOUND);
        let unrecorded = status(&app, "unrecorded.zip", auth_headers("member-ws-1")).await;
        assert_eq!(unrecorded, StatusCode::NOT_FOUND);
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn uploaded_file_is_read_by_a_member_of_its_workspace_only() {
    with_app("upload-owner", |app| async move {
        let path = "run-upload-owned.zip";
        assert_eq!(
            status(&app, path, auth_headers("member-ws-1")).await,
            StatusCode::OK
        );
        assert_eq!(
            status(&app, path, auth_headers("member-ws-2")).await,
            StatusCode::NOT_FOUND
        );
    })
    .await;
}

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
async fn recorded_file_missing_on_disk_is_not_found() {
    with_app("missing", |app| async move {
        let missing = status(&app, "run-1%2Fgone.zip", auth_headers("member-ws-1")).await;
        assert_eq!(missing, StatusCode::NOT_FOUND);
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

#[tokio::test(flavor = "multi_thread")]
async fn upload_name_without_an_upload_row_is_not_found() {
    with_app("unowned", |app| async move {
        let path = "run-upload-unowned.zip";
        let status = status(&app, path, auth_headers("member-ws-1")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    })
    .await;
}
