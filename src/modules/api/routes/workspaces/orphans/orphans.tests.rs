use super::orphans_support::{harness, KEY};
use reqwest::StatusCode;
use serde_json::json;
use std::sync::atomic::Ordering;

const DELETE: &str = r#"{"dry_run": false}"#;

#[tokio::test(flavor = "multi_thread")]
async fn only_the_service_key_may_call_the_route() {
    let stack = harness().await;
    stack.add("ws-gone-auth");
    for key in [None, Some("wrong"), Some("")] {
        assert_eq!(
            stack.call(key, Some(DELETE)).await.0,
            StatusCode::UNAUTHORIZED
        );
    }
    assert_eq!(
        stack.auth_calls.load(Ordering::SeqCst),
        0,
        "no Auth Service call before the key is checked"
    );
    assert_eq!(stack.rows("ws-gone-auth"), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_call_without_dry_run_false_only_reports() {
    let stack = harness().await;
    stack.add("ws-gone-dry");
    stack.add("ws-live-dry");
    for body in [None, Some("{}"), Some(r#"{"dry_run": true}"#)] {
        let (status, report) = stack.call(Some(KEY), body).await;
        // `{}` is refused (no field); an empty body or `true` is a dry run.
        if body == Some("{}") {
            assert_eq!(status, StatusCode::BAD_REQUEST);
            continue;
        }
        assert_eq!(status, StatusCode::OK);
        assert_eq!(report["dry_run"], true);
        assert_eq!(report["orphaned"], json!(["ws-gone-dry"]));
        assert_eq!(report["deleted"], json!([]));
    }
    assert_eq!(
        (stack.rows("ws-gone-dry"), stack.rows("ws-live-dry")),
        (1, 1)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_real_run_deletes_only_the_workspaces_auth_service_lost() {
    let stack = harness().await;
    for id in ["ws-gone-a", "ws-gone-b", "ws-live", "legacy-unassigned"] {
        stack.add(id);
    }
    let body = r#"{"dry_run": false, "workspace_ids": ["ws-gone-a", "ws-gone-b"]}"#;
    let (status, report) = stack.call(Some(KEY), Some(body)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(report["orphaned"], json!(["ws-gone-a", "ws-gone-b"]));
    assert_eq!(
        report["checked"], 3,
        "the protected id is not even asked about"
    );
    assert_eq!((stack.rows("ws-gone-a"), stack.rows("ws-gone-b")), (0, 0));
    assert_eq!(
        stack.auth_calls.load(Ordering::SeqCst),
        3,
        "one check, then one more before each delete"
    );
    assert_eq!(
        (stack.rows("ws-live"), stack.rows("legacy-unassigned")),
        (1, 1)
    );
    assert_eq!(
        stack.call(Some(KEY), None).await.1["orphaned"],
        json!([]),
        "a second run finds nothing"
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
