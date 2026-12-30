//! Verifies that the System evidence rule binds agent reviews and result submits, not person reviews.
use std::sync::Arc;

use serde_json::json;

use crate::modules::api::service::runs_lifecycle_service::runs_plan_gate::require_review;
use crate::modules::api::service::runs_lifecycle_service::runs_plan_store::save_plan;
use crate::modules::api::service::{
    save_run, submit_run_result_state, ApiError, AppState, EvidenceKind, PlanStatus,
    ReviewDecision, ReviewerKind, Run, RunExecutionTarget, RunPlan, RunStatus, RunStepResult,
    RunTrigger, StepStatus, StoredRun, SubmitRunResultRequest,
};
use crate::modules::api::service_tests::pr_validations_test_support::{fixture, SYSTEM_ID};

/// A state with an `email` rule on the System and a Run of an `email` Flow with weak evidence.
/// A review needs a `Done` Run; a result submit needs a `Ready` one.
async fn gated_state(status: RunStatus) -> Arc<AppState> {
    let (state, _) = fixture().await;
    flow(&state, "mail", &["email"]);
    rule(&state, "email");
    seed_run(&state, "run-mail", "mail", status);
    seed_plan(&state, "run-mail");
    state
}

/// The refusal text the System evidence rule gives, read from the rule itself.
fn refusal_text() -> String {
    if let ApiError::Conflict(text) = super::refusal("email") {
        text
    } else {
        "not a Conflict refusal".to_string()
    }
}

/// Inserts a Flow of the System with the given tags.
fn flow(state: &AppState, id: &str, tags: &[&str]) {
    let data = json!({"id": id, "system_id": SYSTEM_ID, "name": id, "created_at": "2026-11-01T00:00:00Z", "tags": tags}).to_string();
    state
        .with_db(|db| {
            db.execute(
                "INSERT INTO flows (id, data, created_at) VALUES ($1, $2, '2026-11-01')",
                &[&id, &data],
            )?;
            Ok(())
        })
        .expect("flow");
}

fn rule(state: &AppState, kind: &str) {
    state.with_db(|db| {
        db.execute("INSERT INTO system_rules (system_id, rule_kind, area_kind, detail, created_at) VALUES ($1, 'evidence_rule', $2, 'd', 'now')", &[&SYSTEM_ID, &kind])?;
        Ok(())
    }).expect("rule");
}

/// Inserts a ready Run of the Flow with weaker evidence, so a review or submit reaches the rule.
fn seed_run(state: &AppState, run_id: &str, flow_id: &str, status: RunStatus) {
    let run = Run {
        id: run_id.to_string(),
        flow_id: flow_id.to_string(),
        status,
        confidence: None,
        agent_result: None,
        agent_summary: None,
        agent_summary_spans: None,
        report: None,
        report_answers: None,
        blocked_bucket: None,
        review_decision: None,
        reviewer_kind: None,
        review_note: None,
        created_at: "2026-12-25T00:00:00Z".to_string(),
        finished_at: None,
        reviewed_at: None,
        archived_at: None,
        deleted_at: None,
        trigger: RunTrigger::Manual,
        environment: None,
        execution_target: Some(RunExecutionTarget::LocalAgent),
        steps: None,
        evidence_strength: Some("weaker".to_string()),
        usage: None,
    };
    state
        .with_db(|db| {
            save_run(
                db,
                &StoredRun {
                    run,
                    manager_current: None,
                    manager_last_result: None,
                    manager_langsmith: None,
                    trace_id: None,
                    traceparent: None,
                    harness_job_id: None,
                    child_results: None,
                },
            )
        })
        .expect("run saved");
}

/// Saves a plan for the Run; the review gate only needs a saved plan to reach the rule.
fn seed_plan(state: &AppState, run_id: &str) {
    let plan = RunPlan {
        status: PlanStatus::Approved,
        approved_by_kind: None,
        created_at: "2026-12-25T00:00:00Z".to_string(),
        areas: Vec::new(),
    };
    state
        .with_db(|db| save_plan(db, run_id, &plan, "2026-12-25T00:00:00Z"))
        .expect("plan saved");
}

fn step(key: &str, status: StepStatus, kinds: Vec<EvidenceKind>) -> RunStepResult {
    RunStepResult {
        key: key.to_string(),
        status,
        duration_ms: Some(10),
        note: None,
        evidence: vec![format!("{key}-ref")],
        evidence_kinds: kinds,
    }
}

fn result_request(steps: Vec<RunStepResult>) -> SubmitRunResultRequest {
    SubmitRunResultRequest {
        steps,
        report: Some("checked".to_string()),
        agent_summary_spans: None,
        report_answers: None,
        confidence: Some(0.9),
        usage: None,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn agent_pass_under_the_rule_with_weak_evidence_is_refused() {
    let state = gated_state(RunStatus::Done).await;
    let result = require_review(
        &state,
        "run-mail",
        ReviewDecision::Pass,
        ReviewerKind::Agent,
    );
    assert!(
        matches!(&result, Err(ApiError::Conflict(text)) if text.contains(&refusal_text())),
        "{result:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn agent_exception_under_the_rule_with_weak_evidence_is_refused() {
    let state = gated_state(RunStatus::Done).await;
    let result = require_review(
        &state,
        "run-mail",
        ReviewDecision::Exception,
        ReviewerKind::Agent,
    );
    assert!(
        matches!(&result, Err(ApiError::Conflict(text)) if text.contains(&refusal_text())),
        "{result:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn person_pass_under_the_rule_with_weak_evidence_is_allowed() {
    let state = gated_state(RunStatus::Done).await;
    let result = require_review(
        &state,
        "run-mail",
        ReviewDecision::Pass,
        ReviewerKind::Human,
    );
    assert!(result.is_ok(), "{result:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn text_only_passed_submit_under_the_rule_is_refused() {
    let state = gated_state(RunStatus::Ready).await;
    let steps = vec![step("s1", StepStatus::Passed, vec![EvidenceKind::Text])];
    let result = submit_run_result_state(&state, "run-mail", result_request(steps));
    assert!(
        matches!(&result, Err(ApiError::Conflict(text)) if text.contains(&refusal_text())),
        "{result:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn all_failed_submit_under_the_rule_is_not_refused_by_it() {
    let state = gated_state(RunStatus::Ready).await;
    let steps = vec![step("s1", StepStatus::Failed, vec![EvidenceKind::Text])];
    let result = submit_run_result_state(&state, "run-mail", result_request(steps));
    assert!(result.is_ok(), "{result:?}");
}
