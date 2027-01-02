use super::*;
use crate::modules::api::service::Run;
use crate::modules::api::service_tests::{
    merge_from_manager,
    pr_validations_seed::{seed_flow, seed_run, RunSeed},
    pr_validations_test_support::{fixture_with_web_app_url, get, link, SHA, SYSTEM_ID},
    PrGateApproval,
};

const OLD: &str = "2026-11-01T00:00:00Z";

#[test]
fn stored_run_deserializes_every_review_decision() {
    for (value, decision) in [
        ("pass", ReviewDecision::Pass),
        ("block", ReviewDecision::Block),
        ("exception", ReviewDecision::Exception),
    ] {
        let stored: StoredRun = serde_json::from_value(serde_json::json!({
            "id": "run-1", "flow_id": "flow-1", "status": "blocked", "confidence": null,
            "agent_result": null, "agent_summary": null, "report": "Checkout failed before payment.",
            "blocked_bucket": "product_bug", "review_decision": value,
            "review_note": "Do not ship checkout regression.", "created_at": "2026-07-26T00:00:00Z",
            "finished_at": null, "reviewed_at": "2026-07-26T01:00:00Z", "manager_current": null,
            "manager_last_result": null, "manager_langsmith": null
        }))
        .expect("stored run should deserialize a documented review decision");
        assert_eq!(stored.run.review_decision, Some(decision));
    }
}

/// Builds a state whose database holds the test Flow and Run.
fn seeded_state(name: &str) -> std::sync::Arc<AppState> {
    let root = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
    let settings = Settings {
        bind_addr: "127.0.0.1:0".to_string(),
        database_url: test_database_url(),
        artifacts_dir: root.join("artifacts"),
        manager_base_url: "http://127.0.0.1:5790".to_string(),
        api_base_url: "http://127.0.0.1:8787".to_string(),
        langsmith_api_key: None,
        langsmith_api_url: "https://api.smith.langchain.com/api/v1".to_string(),
        mcp_readonly_tools_enabled: true,
        mcp_mutating_tools_enabled: true,
        mcp_require_auth: false,
        mcp_api_key: None,
        mcp_gateway_context_secret: None,
        user_management: UserManagementSettings::default(),
        cors_allowed_origins: Vec::new(),
        web_app_url: None,
    };
    let state = std::sync::Arc::new(AppState::new(settings).expect("app state created"));
    {
        let mut db = state.lock_db().expect("db lock");
        save_flow_for_test(&mut db, &flow_for_test()).expect("flow saved");
        let mut stored = stored_run_for_test();
        stored.run.status = RunStatus::Done;
        stored.run.evidence_strength = Some("strong".to_string());
        save_run_for_test(&mut db, &stored).expect("run saved");
    }
    state
}

/// Loads the seeded Run `run-1`.
fn load_test_run(state: &AppState) -> StoredRun {
    state
        .with_db(|db| load_run(db, "run-1")?.ok_or(ApiError::NotFound))
        .expect("run loaded")
}

/// Saves the seeded Run `run-1`.
fn save_test_run(state: &AppState, stored: &StoredRun) {
    state.with_db(|db| save_run(db, stored)).expect("run saved");
}

/// Sets the status of the seeded Run `run-1`.
fn set_run_status(state: &AppState, status: RunStatus) {
    let mut stored = load_test_run(state);
    stored.run.status = status;
    save_test_run(state, &stored);
}

#[test]
fn pass_review_of_an_unfinished_run_is_refused_but_block_is_allowed() {
    let state = seeded_state("fideslayer-unfinished-pass");
    save_test_plan(&state);
    for status in [
        RunStatus::Ready,
        RunStatus::Initializing,
        RunStatus::Running,
    ] {
        let not_started = status == RunStatus::Ready;
        set_run_status(&state, status);
        let error = review_run_state(&state, "run-1", ReviewDecision::Pass, None)
            .expect_err("pass refused");
        if not_started {
            assert!(matches!(error, ApiError::RunNotStarted));
        } else {
            assert!(matches!(error, ApiError::RunNotFinished));
        }
        review_run_state(&state, "run-1", ReviewDecision::Block, None).expect("block allowed");
    }
    let mut stored = load_test_run(&state);
    stored.run.status = RunStatus::Ready;
    stored.run.execution_target = Some(RunExecutionTarget::LocalAgent);
    save_test_run(&state, &stored);
    let error =
        review_run_state(&state, "run-1", ReviewDecision::Pass, None).expect_err("pass refused");
    assert!(matches!(error, ApiError::ResultNotSubmitted));
}

/// Saves a one-area plan for `run-1`.
fn save_test_plan(state: &AppState) {
    let plan = super::plan_test_support::one_area_plan();
    let mut db = state.lock_db().expect("db lock");
    crate::modules::api::service::runs_lifecycle_service::runs_plan_store::save_plan(
        &mut db,
        "run-1",
        &plan,
        "2026-12-17T00:00:00Z",
    )
    .expect("plan saved");
}

#[test]
fn mcp_review_records_agent_reviewer_kind() {
    let state = seeded_state("fideslayer-reviewer-kind");
    save_test_plan(&state);
    let run =
        review_run_state(&state, "run-1", ReviewDecision::Pass, None).expect("MCP review recorded");
    assert_eq!(run.reviewer_kind, Some(ReviewerKind::Agent));
}

#[test]
fn pass_review_without_a_saved_plan_is_rejected_but_block_is_allowed() {
    let state = seeded_state("fideslayer-plan-gate");
    let error = review_run_state(&state, "run-1", ReviewDecision::Pass, None)
        .expect_err("no plan, no pass");
    assert!(matches!(error, ApiError::Conflict(_)));
    review_run_state(&state, "run-1", ReviewDecision::Block, None).expect("block needs no plan");
    save_test_plan(&state);
    review_run_state(&state, "run-1", ReviewDecision::Exception, None).expect("plan present");
}

#[test]
fn exception_review_without_a_saved_plan_is_rejected() {
    let state = seeded_state("fideslayer-plan-gate-exception");
    let error = review_run_state(&state, "run-1", ReviewDecision::Exception, None)
        .expect_err("no plan, no exception");
    assert!(matches!(error, ApiError::Conflict(_)));
}

/// The MCP tool `record_review_decision` goes through the same plan gate as REST review.
#[test]
fn mcp_review_without_a_saved_plan_is_refused() {
    let state = seeded_state("fideslayer-plan-gate-mcp");
    let call = |decision: &str| {
        let args = serde_json::json!({"run_id": "run-1", "decision": decision});
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime")
            .block_on(crate::modules::api::service::mcp_tool_call(
                &state,
                "record_review_decision",
                &args,
                None,
            ))
    };
    assert!(call("pass").is_err());
    assert!(call("exception").is_err());
    assert!(call("block").is_ok());
}

#[test]
fn a_person_may_pass_a_run_with_weak_evidence_but_an_agent_may_not() {
    let state = seeded_state("fideslayer-person-weak-evidence");
    save_test_plan(&state);
    let mut stored = load_test_run(&state);
    stored.run.evidence_strength = Some("weaker".to_string());
    save_test_run(&state, &stored);
    let gate = crate::modules::api::service::runs_lifecycle_service::runs_plan_gate::require_review;
    state
        .with_db(|db| gate(db, "run-1", ReviewDecision::Pass, ReviewerKind::Human))
        .expect("person may pass");
    let error = state
        .with_db(|db| gate(db, "run-1", ReviewDecision::Pass, ReviewerKind::Agent))
        .expect_err("agent refused");
    assert!(matches!(error, ApiError::Conflict(_)));
}

#[test]
fn a_result_clears_a_pass_recorded_before_the_result() {
    let state = seeded_state("fideslayer-result-clears-pass");
    let mut stored = load_test_run(&state);
    stored.run.status = RunStatus::Ready;
    stored.run.execution_target = Some(RunExecutionTarget::LocalAgent);
    stored
        .run
        .record_review_as(ReviewDecision::Pass, ReviewerKind::Human);
    stored.run.review_note = Some("early".to_string());
    save_test_run(&state, &stored);
    submit_run_result_state(&state, "run-1", passing_request()).expect("result submitted");
    let run = load_test_run(&state).run;
    assert_eq!(run.status, RunStatus::Done);
    assert_eq!(run.review_decision, None);
    assert_eq!(run.reviewer_kind, None);
    assert_eq!(run.reviewed_at, None);
    assert!(run
        .review_note
        .as_deref()
        .is_some_and(|note| note.starts_with("An earlier pass was cleared")));
}

#[test]
fn a_cleared_pass_keeps_an_earlier_note_until_a_new_review() {
    let mut run = stored_run_for_test().run;
    run.status = RunStatus::Ready;
    run.record_review_as(ReviewDecision::Pass, ReviewerKind::Human);
    run.review_note = Some("early".to_string());
    assert!(run.clear_unfinished_pass());
    assert!(run
        .review_note
        .as_deref()
        .is_some_and(|note| note.ends_with("Earlier note: early")));
    run.record_review_as(ReviewDecision::Block, ReviewerKind::Human);
    assert_eq!(run.review_note, None);
}

#[test]
fn a_result_keeps_a_block_recorded_before_the_result() {
    let mut run = stored_run_for_test().run;
    run.status = RunStatus::Ready;
    run.execution_target = Some(RunExecutionTarget::LocalAgent);
    run.record_review_as(ReviewDecision::Block, ReviewerKind::Agent);
    let request: SubmitRunResultRequest = serde_json::from_value(serde_json::json!({
        "steps": [{"key": "open", "status": "passed"}]
    }))
    .expect("request");
    apply_run_result(&mut run, request).expect("result applies");
    assert_eq!(run.review_decision, Some(ReviewDecision::Block));
}

#[test]
fn a_cleared_pass_leaves_no_review_actor() {
    let state = seeded_state("fideslayer-cleared-review-actor");
    let origin = crate::modules::api::action_origin::WriteOrigin::unknown();
    crate::modules::api::action_origin_store::record_origin(
        &state,
        crate::modules::api::action_origin::RecordType::RunReview,
        "run-1",
        "user-1",
        &origin,
        "2026-12-28T00:00:00Z",
    )
    .expect("review origin recorded");
    let mut stored = load_test_run(&state);
    stored
        .run
        .record_review_as(ReviewDecision::Pass, ReviewerKind::Agent);
    save_test_run(&state, &stored);
    let review_actor = |state: &AppState| {
        state
            .with_db(|db| {
                crate::modules::api::action_origin_actor_read::load_run_actors(db, "run-1")
            })
            .expect("actors")
            .1
    };
    assert!(review_actor(&state).is_some());
    stored.run.review_decision = None;
    save_test_run(&state, &stored);
    assert!(review_actor(&state).is_none());
}

/// Builds a result that passes one step.
fn passing_request() -> SubmitRunResultRequest {
    serde_json::from_value(serde_json::json!({
        "steps": [{"key": "open", "status": "passed"}]
    }))
    .expect("request")
}

/// Applies a one-step passing result to `run`.
fn apply_passing_result(run: &mut Run) {
    apply_run_result(run, passing_request()).expect("result applies");
}

/// Seeds Run `run-1` in `status` under `approval`, applies `change`, optionally submits a passing result, and returns the verdict and decision.
async fn seeded_verdict(
    approval: PrGateApproval,
    status: &str,
    submit: bool,
    change: impl FnOnce(&mut StoredRun),
) -> (serde_json::Value, Option<ReviewDecision>) {
    let (state, base) = fixture_with_web_app_url(None, Some("webhook-test-secret")).await;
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
    let gate = if matches!(approval, PrGateApproval::HumanReview) {
        "human_review"
    } else {
        "agent_result"
    };
    state
        .with_db(|db| {
            db.execute(
                "UPDATE systems SET pr_gate_approval = $1 WHERE id::text = $2",
                &[&gate, &SYSTEM_ID],
            )?;
            Ok(())
        })
        .expect("gate set");
    let mut stored = load_test_run(&state);
    change(&mut stored);
    save_test_run(&state, &stored);
    if submit {
        submit_run_result_state(&state, "run-1", passing_request()).expect("result submitted");
    }
    let (code, body) = get(&base, SYSTEM_ID, "gha-main", &format!("?sha={SHA}")).await;
    assert_eq!(code, reqwest::StatusCode::OK);
    (body, load_test_run(&state).run.review_decision)
}

#[tokio::test(flavor = "multi_thread")]
async fn early_pass_then_local_result_stays_pending_in_both_modes() {
    for approval in [PrGateApproval::AgentResult, PrGateApproval::HumanReview] {
        let (body, decision) = seeded_verdict(approval, "ready", true, |stored| {
            stored.run.execution_target = Some(RunExecutionTarget::LocalAgent);
            stored
                .run
                .record_review_as(ReviewDecision::Pass, ReviewerKind::Human);
        })
        .await;
        assert_eq!(body["status"], "pending", "{approval:?}");
        assert_eq!(decision, None, "{approval:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn early_pass_then_remote_result_stays_pending_in_both_modes() {
    for approval in [PrGateApproval::AgentResult, PrGateApproval::HumanReview] {
        let (body, decision) = seeded_verdict(approval, "running", false, |stored| {
            stored
                .run
                .record_review_as(ReviewDecision::Pass, ReviewerKind::Human);
            let status = serde_json::json!({
                "ok": true, "current": null, "last_result": null,
                "agent_report": {"score": 0.9}, "langsmith": null
            });
            merge_from_manager(stored, &status);
        })
        .await;
        assert_eq!(body["status"], "pending", "{approval:?}");
        assert_eq!(decision, None, "{approval:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn person_pass_after_result_is_approved_in_both_modes() {
    for approval in [PrGateApproval::AgentResult, PrGateApproval::HumanReview] {
        let (body, _) = seeded_verdict(approval, "ready", false, |stored| {
            stored.run.execution_target = Some(RunExecutionTarget::LocalAgent);
            apply_passing_result(&mut stored.run);
            stored
                .run
                .record_review_as(ReviewDecision::Pass, ReviewerKind::Human);
        })
        .await;
        assert_eq!(body["status"], "approved", "{approval:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn agent_pass_after_result_is_approved_only_without_human_review() {
    for (approval, verdict) in [
        (PrGateApproval::AgentResult, "approved"),
        (PrGateApproval::HumanReview, "pending"),
    ] {
        let (body, _) = seeded_verdict(approval, "ready", false, |stored| {
            stored.run.execution_target = Some(RunExecutionTarget::LocalAgent);
            apply_passing_result(&mut stored.run);
            stored
                .run
                .record_review_as(ReviewDecision::Pass, ReviewerKind::Agent);
        })
        .await;
        assert_eq!(body["status"], verdict, "{approval:?}");
    }
}
