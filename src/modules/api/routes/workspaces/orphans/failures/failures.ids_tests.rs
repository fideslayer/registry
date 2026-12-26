use super::orphans_support::{harness, KEY};
use reqwest::StatusCode;
use serde_json::{json, Value};

/// The error text of a response, after checking that it carries a trace code.
fn message(body: &Value) -> String {
    assert!(
        body["trace_id"]
            .as_str()
            .is_some_and(|code| !code.is_empty()),
        "trace_id in {body}"
    );
    body["error"].as_str().expect("error text").to_string()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_real_run_without_ids_or_with_an_empty_list_is_a_400_and_deletes_nothing() {
    let stack = harness().await;
    stack.add("ws-gone-a");
    for body in [
        r#"{"dry_run": false}"#,
        r#"{"dry_run": false, "workspace_ids": []}"#,
    ] {
        let (status, answer) = stack.call(Some(KEY), Some(body)).await;
        let text = message(&answer);
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(
            text.contains("dry run first") && text.contains("workspace_ids"),
            "{text}"
        );
    }
    assert_eq!(
        stack.auth_calls.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "refused before any Auth Service call"
    );
    assert_eq!(stack.rows("ws-gone-a"), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_live_or_protected_or_unknown_id_among_the_ids_deletes_nothing() {
    let stack = harness().await;
    for id in ["ws-gone-a", "ws-live", "legacy-unassigned"] {
        stack.add(id);
    }
    let body = r#"{"dry_run": false, "workspace_ids": ["ws-gone-a", "ws-live", "legacy-unassigned", "ws-unknown"]}"#;
    let (status, answer) = stack.call(Some(KEY), Some(body)).await;
    let text = message(&answer);
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(text.contains("Nothing was deleted"), "{text}");
    for id in ["ws-live", "legacy-unassigned", "ws-unknown"] {
        assert!(text.contains(id), "{id} is named in {text}");
    }
    assert!(
        !text.contains("ws-gone-a"),
        "the real orphan is not named as wrong: {text}"
    );
    assert_eq!(
        (
            stack.rows("ws-gone-a"),
            stack.rows("ws-live"),
            stack.rows("legacy-unassigned")
        ),
        (1, 1, 1)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_orphan_that_is_not_named_stays_and_is_reported() {
    let stack = harness().await;
    for id in ["ws-gone-a", "ws-gone-b"] {
        stack.add(id);
    }
    let body = r#"{"dry_run": false, "workspace_ids": ["ws-gone-a"]}"#;
    let (status, answer) = stack.call(Some(KEY), Some(body)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(answer["deleted"], json!([["ws-gone-a", 1]]));
    assert_eq!(answer["untouched"], json!(["ws-gone-b"]));
    assert_eq!((stack.rows("ws-gone-a"), stack.rows("ws-gone-b")), (0, 1));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_workspace_that_comes_back_before_its_delete_stays() {
    let stack = harness().await;
    stack.add("ws-flip-a");
    let body = r#"{"dry_run": false, "workspace_ids": ["ws-flip-a"]}"#;
    let (status, answer) = stack.call(Some(KEY), Some(body)).await;
    let text = message(&answer);
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(
        text.contains("exists in Auth Service again") && text.contains("ws-flip-a"),
        "{text}"
    );
    assert_eq!(stack.rows("ws-flip-a"), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_recheck_after_a_delete_does_not_claim_that_nothing_was_deleted() {
    let stack = harness().await;
    for id in ["ws-gone-a", "ws-gone-fail2"] {
        stack.add(id);
    }
    let body = r#"{"dry_run": false, "workspace_ids": ["ws-gone-a", "ws-gone-fail2"]}"#;
    let (status, answer) = stack.call(Some(KEY), Some(body)).await;
    let text = message(&answer);
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(
        text.contains("Already deleted: [ws-gone-a]") && text.contains("[ws-gone-fail2]"),
        "{text}"
    );
    assert!(!text.contains("Nothing was deleted"), "{text}");
    assert_eq!(
        (stack.rows("ws-gone-a"), stack.rows("ws-gone-fail2")),
        (0, 1)
    );
}
