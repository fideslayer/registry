use super::pr_validations_seed::{seed_flow, seed_run, RunSeed};
use super::pr_validations_test_support::{fixture, get, link, SHA, SYSTEM_ID};
use reqwest::StatusCode;
use serde_json::{json, Value};

const OLD: &str = "2026-11-01T00:00:00Z";

/// Seeds one Run of the System's linked repository and returns the verdict body.
async fn verdict_of(status: &str, review: Option<&str>) -> Value {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    seed_flow(&state, "flow-checkout", SYSTEM_ID);
    let run = RunSeed {
        id: "run-1",
        flow_id: "flow-checkout",
        repository_id: "123",
        created_at: OLD,
        status,
        review,
    };
    seed_run(&state, &run);
    let (code, body) = get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}")).await;
    assert_eq!(code, StatusCode::OK, "{status} {review:?}");
    body
}

#[tokio::test(flavor = "multi_thread")]
async fn passing_review_approves() {
    let body = verdict_of("done", Some("pass")).await;
    assert_eq!(
        body,
        json!({"status": "approved", "run_id": "run-1", "report_url": null})
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn review_exception_approves() {
    assert_eq!(
        verdict_of("done", Some("exception")).await["status"],
        "approved"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn blocking_review_rejects() {
    assert_eq!(
        verdict_of("done", Some("block")).await["status"],
        "rejected"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn failed_stopped_or_blocked_run_fails() {
    for status in ["failed", "stopped", "blocked"] {
        assert_eq!(
            verdict_of(status, None).await["status"],
            "failed",
            "{status}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn unfinished_or_unreviewed_run_is_pending() {
    for (status, review) in [("running", None), ("ready", None), ("done", None)] {
        assert_eq!(
            verdict_of(status, review).await["status"],
            "pending",
            "{status}"
        );
    }
}

/// Sets the System to `human_review`, seeds a passing Run with the given reviewer kind, and
/// returns the verdict body.
async fn human_review_verdict(reviewer_kind: Option<&str>) -> Value {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    seed_flow(&state, "flow-checkout", SYSTEM_ID);
    seed_run(
        &state,
        &RunSeed {
            id: "run-1",
            flow_id: "flow-checkout",
            repository_id: "123",
            created_at: OLD,
            status: "done",
            review: Some("pass"),
        },
    );
    let data = json!({"id": "run-1", "flow_id": "flow-checkout", "status": "done", "review_decision": "pass", "reviewer_kind": reviewer_kind, "created_at": OLD}).to_string();
    state
        .with_db(|db| {
            db.execute("UPDATE runs SET data = $1 WHERE id = 'run-1'", &[&data])?;
            db.execute(
                "UPDATE systems SET pr_gate_approval = 'human_review' WHERE id::text = $1",
                &[&SYSTEM_ID],
            )?;
            Ok(())
        })
        .expect("human review setting and reviewer kind saved");
    let (code, body) = get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}")).await;
    assert_eq!(code, StatusCode::OK, "{reviewer_kind:?}");
    body
}

#[tokio::test(flavor = "multi_thread")]
async fn human_review_setting_keeps_agent_review_pending() {
    for reviewer_kind in [Some("agent"), None] {
        assert_eq!(
            human_review_verdict(reviewer_kind).await["status"],
            "pending",
            "{reviewer_kind:?}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn human_review_setting_approves_human_review() {
    assert_eq!(
        human_review_verdict(Some("human")).await["status"],
        "approved"
    );
}
