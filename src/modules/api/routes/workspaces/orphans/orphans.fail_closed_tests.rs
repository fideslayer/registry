use super::orphans_support::{harness, KEY};
use reqwest::StatusCode;
use std::sync::atomic::Ordering;

const DELETE: &str = r#"{"dry_run": false}"#;

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_auth_service_call_deletes_nothing() {
    let stack = harness().await;
    stack.add("ws-gone-fail");
    stack.auth_down.store(true, Ordering::SeqCst);
    assert!(stack
        .call(Some(KEY), Some(DELETE))
        .await
        .0
        .is_server_error());
    assert_eq!(stack.rows("ws-gone-fail"), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_id_that_auth_service_leaves_unanswered_deletes_nothing() {
    let stack = harness().await;
    stack.add("ws-gone-silent");
    stack.add("ws-silent");
    assert_eq!(
        stack.call(Some(KEY), Some(DELETE)).await.0,
        StatusCode::CONFLICT
    );
    let (status, _) = stack
        .call(Some(KEY), Some(r#"{"dry_run": false, "extra": 1}"#))
        .await;
    assert_eq!(
        status,
        StatusCode::BAD_REQUEST,
        "an unknown field is refused"
    );
    assert_eq!(
        (stack.rows("ws-gone-silent"), stack.rows("ws-silent")),
        (1, 1)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn many_workspaces_are_asked_about_in_chunks_of_200() {
    let stack = harness().await;
    for index in 0..450 {
        stack.add(&format!("ws-live-{index:03}"));
    }
    let (status, report) = stack.call(Some(KEY), None).await;
    assert_eq!(
        (status, report["checked"].as_u64()),
        (StatusCode::OK, Some(450))
    );
    assert_eq!(stack.auth_calls.load(Ordering::SeqCst), 3);
}
