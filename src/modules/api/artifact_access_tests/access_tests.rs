use axum::http::{HeaderMap, StatusCode};

use super::artifact_app_support::{status, with_app};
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
