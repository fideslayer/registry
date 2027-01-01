use axum::http::{HeaderMap, StatusCode};

use super::artifact_app_support::{status, with_app};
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
async fn recorded_file_missing_on_disk_is_not_found() {
    with_app("missing", |app| async move {
        let missing = status(&app, "run-1%2Fgone.zip", auth_headers("member-ws-1")).await;
        assert_eq!(missing, StatusCode::NOT_FOUND);
    })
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
