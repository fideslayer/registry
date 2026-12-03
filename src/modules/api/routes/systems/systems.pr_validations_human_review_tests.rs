use super::super::pr_validations_seed::{seed_flow, seed_run, RunSeed};
use super::super::pr_validations_test_support::{fixture, get, link, SHA, SYSTEM_ID};
use super::OLD;
use crate::modules::api::service::{load_run, save_run, ReviewDecision, ReviewerKind};
use serde_json::Value;

/// Seeds a Run, records its review through the real record path, and returns the verdict body.
/// The gate rule is set in SQL because the API now refuses `human_review` (#290).
async fn human_review_verdict(
    status: &'static str,
    review: Option<ReviewDecision>,
    reviewer: ReviewerKind,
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
        review: None,
    };
    seed_run(&state, &run);
    state
        .with_db(|db| {
            db.execute(
                "UPDATE systems SET pr_gate_approval = 'human_review' WHERE id::text = $1",
                &[&SYSTEM_ID],
            )?;
            if let Some(decision) = review {
                let mut stored = load_run(db, "run-1")?.expect("run seeded");
                stored.run.record_review_as(decision, reviewer);
                save_run(db, &stored)?;
            }
            Ok(())
        })
        .expect("human_review saved");
    get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}"))
        .await
        .1
}

#[tokio::test(flavor = "multi_thread")]
async fn human_review_setting_needs_a_human_review() {
    let pass = Some(ReviewDecision::Pass);
    assert_eq!(
        human_review_verdict("done", pass, ReviewerKind::Agent).await["status"],
        "pending"
    );
    assert_eq!(
        human_review_verdict("done", pass, ReviewerKind::Human).await["status"],
        "approved"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn human_review_exception_needs_a_human_review() {
    let exception = Some(ReviewDecision::Exception);
    assert_eq!(
        human_review_verdict("done", exception, ReviewerKind::Agent).await["status"],
        "pending"
    );
    assert_eq!(
        human_review_verdict("done", exception, ReviewerKind::Human).await["status"],
        "approved"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn human_review_block_is_rejected_for_a_human_reviewer() {
    assert_eq!(
        human_review_verdict("done", Some(ReviewDecision::Block), ReviewerKind::Human).await
            ["status"],
        "rejected"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn human_review_failed_run_fails_the_gate() {
    assert_eq!(
        human_review_verdict("failed", None, ReviewerKind::Human).await["status"],
        "failed"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn verdict_for_a_linked_system_missing_its_row_is_not_found() {
    let (state, base) = fixture().await;
    link(&base, SYSTEM_ID, "123", "owner/name").await;
    // Foreign keys are off for this one connection only, so the link can outlive its System row.
    state
        .with_db(|db| {
            db.batch_execute("SET session_replication_role = replica")?;
            db.execute("DELETE FROM systems WHERE id::text = $1", &[&SYSTEM_ID])?;
            db.batch_execute("SET session_replication_role = origin")?;
            Ok(())
        })
        .expect("system row removed");
    let (status, _body) = get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}")).await;
    assert_eq!(status, reqwest::StatusCode::NOT_FOUND);
}
