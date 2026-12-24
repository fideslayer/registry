use super::orphans_support::{harness, KEY};
use reqwest::StatusCode;
use serde_json::json;

const DELETE: &str =
    r#"{"dry_run": false, "workspace_ids": ["ws-gone-a", "ws-gone-b", "ws-gone-c"]}"#;
const RETRY: &str = r#"{"dry_run": false, "workspace_ids": ["ws-gone-b", "ws-gone-c"]}"#;

/// Makes every delete of a System of `ws-gone-b` fail, as a broken database row would.
const BREAK_B: &str =
    "CREATE FUNCTION break_b() RETURNS trigger AS $$ BEGIN RAISE EXCEPTION 'boom'; END $$ \
    LANGUAGE plpgsql; CREATE TRIGGER break_b BEFORE DELETE ON systems FOR EACH ROW \
    WHEN (OLD.workspace_id = 'ws-gone-b') EXECUTE FUNCTION break_b();";
const FIX_B: &str = "DROP TRIGGER break_b ON systems;";

#[tokio::test(flavor = "multi_thread")]
async fn a_delete_that_fails_midway_reports_what_was_done_and_a_retry_finishes() {
    let stack = harness().await;
    for id in ["ws-gone-a", "ws-gone-b", "ws-gone-c", "ws-live"] {
        stack.add(id);
    }
    stack
        .state
        .with_db(|db| Ok(db.batch_execute(BREAK_B)?))
        .expect("trigger");
    let (status, body) = stack.call(Some(KEY), Some(DELETE)).await;
    let text = body["error"].as_str().expect("error text");
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(body["trace_id"]
        .as_str()
        .is_some_and(|code| !code.is_empty()));
    assert!(
        text.contains("ws-gone-b") && text.contains("[ws-gone-a]"),
        "{text}"
    );
    assert!(
        text.contains("retry is safe")
            && text.contains("[ws-gone-b, ws-gone-c]")
            && !text.contains("boom"),
        "{text}"
    );
    let after_failure = ["ws-gone-a", "ws-gone-b", "ws-gone-c", "ws-live"].map(|id| stack.rows(id));
    assert_eq!(
        after_failure,
        [0, 1, 1, 1],
        "a is gone, b rolled back, c not reached"
    );

    stack
        .state
        .with_db(|db| Ok(db.batch_execute(FIX_B)?))
        .expect("fix");
    let (status, retry) = stack.call(Some(KEY), Some(RETRY)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        retry["orphaned"],
        json!(["ws-gone-b", "ws-gone-c"]),
        "the retry finds the rest"
    );
    assert_eq!(
        ["ws-gone-b", "ws-gone-c", "ws-live"].map(|id| stack.rows(id)),
        [0, 0, 1]
    );
}
