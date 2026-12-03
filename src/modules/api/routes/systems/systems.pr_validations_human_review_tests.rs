use super::super::pr_validations_seed::{seed_flow, seed_run, RunSeed};
use super::super::pr_validations_test_support::{fixture, get, link, SHA, SYSTEM_ID};
use super::OLD;
use serde_json::Value;

/// Sets `human_review`, seeds a Run with a status, review and reviewer kind, returns the verdict body.
async fn human_review_verdict(
    status: &'static str,
    review: Option<&'static str>,
    reviewer: &str,
) -> Value {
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
    state
        .with_db(|db| {
            db.execute("UPDATE systems SET pr_gate_approval = 'human_review' WHERE id::text = $1", &[&SYSTEM_ID])?;
            db.execute("UPDATE runs SET data = (data::jsonb || jsonb_build_object('reviewer_kind', $1::text))::text WHERE id = 'run-1'", &[&reviewer])?;
            Ok(())
        })
        .expect("human_review saved");
    get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}"))
        .await
        .1
}

#[tokio::test(flavor = "multi_thread")]
async fn human_review_setting_needs_a_human_review() {
    assert_eq!(
        human_review_verdict("done", Some("pass"), "agent").await["status"],
        "pending"
    );
    assert_eq!(
        human_review_verdict("done", Some("pass"), "human").await["status"],
        "approved"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn human_review_exception_needs_a_human_review() {
    assert_eq!(
        human_review_verdict("done", Some("exception"), "agent").await["status"],
        "pending"
    );
    assert_eq!(
        human_review_verdict("done", Some("exception"), "human").await["status"],
        "approved"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn human_review_block_is_rejected_for_a_human_reviewer() {
    assert_eq!(
        human_review_verdict("done", Some("block"), "human").await["status"],
        "rejected"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn human_review_failed_run_fails_the_gate() {
    assert_eq!(
        human_review_verdict("failed", None, "human").await["status"],
        "failed"
    );
}
