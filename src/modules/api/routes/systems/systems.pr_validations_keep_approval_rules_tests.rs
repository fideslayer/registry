use super::{
    approved_old_run, gate, get, seed_pr_run, setup, PrRun, NEWER, NEW_SHA, OLD, OLD_SHA, SYSTEM_ID,
};
use reqwest::StatusCode;
use serde_json::json;

#[tokio::test(flavor = "multi_thread")]
async fn keeping_system_does_not_reuse_failed_or_rejected_earlier_commit() {
    let cases = [
        ("failed", None),
        ("blocked", None),
        ("done", Some("block")),
        ("running", None),
    ];
    for (status, review) in cases {
        let (state, base) = setup(true).await;
        let run = PrRun {
            id: "run-old",
            status,
            review,
            created_at: OLD,
            pr_number: 7,
            head_sha: OLD_SHA,
        };
        seed_pr_run(&state, &run);
        let (code, body) = gate(&base, "&pr=7").await;
        assert_eq!(code, StatusCode::NOT_FOUND, "{status} {review:?}");
        assert_eq!(body, json!({"reason": "no_run"}), "{status} {review:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn run_on_new_commit_wins_over_earlier_approval() {
    let (state, base) = setup(true).await;
    approved_old_run(&state);
    let run = PrRun {
        id: "run-new",
        status: "running",
        review: None,
        created_at: NEWER,
        pr_number: 7,
        head_sha: NEW_SHA,
    };
    seed_pr_run(&state, &run);
    let (status, body) = gate(&base, "&pr=7").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "pending");
    assert_eq!(body["run_id"], "run-new");
}

#[tokio::test(flavor = "multi_thread")]
async fn approval_of_another_pull_request_is_not_reused() {
    let (state, base) = setup(true).await;
    let run = PrRun {
        id: "run-other",
        status: "done",
        review: Some("pass"),
        created_at: OLD,
        pr_number: 8,
        head_sha: OLD_SHA,
    };
    seed_pr_run(&state, &run);
    let (status, body) = gate(&base, "&pr=7").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"reason": "no_run"}));
}

#[tokio::test(flavor = "multi_thread")]
async fn keeping_system_without_pr_ref_does_not_reuse_approval() {
    let (state, base) = setup(true).await;
    approved_old_run(&state);
    let (status, body) = get(&base, SYSTEM_ID, "gha-branch", &format!("?sha={NEW_SHA}")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({"reason": "no_run"}));
}

#[tokio::test(flavor = "multi_thread")]
async fn request_pr_parameter_is_ignored() {
    let (state, base) = setup(true).await;
    let run = PrRun {
        id: "run-other",
        status: "done",
        review: Some("pass"),
        created_at: OLD,
        pr_number: 8,
        head_sha: OLD_SHA,
    };
    seed_pr_run(&state, &run);
    let (status, body) = gate(&base, "&pr=8").await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body, json!({"reason": "no_run"}));
}
