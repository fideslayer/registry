use super::*;

#[path = "api_comparison_tests.rs"]
mod comparison_tests;

#[test]
fn startup_task_defaults_to_two_bounded_role_distinct_agents() {
    let flow = flow_for_test();
    let run = run_for_test();

    let settings = EnvironmentSettings::default();
    let task = startup_task(&flow, &run, &settings);

    assert_eq!(task["agent_policy"]["requested_agent_count"], 2);
    assert_eq!(task["agent_policy"]["effective_agent_count"], 2);
    assert_eq!(task["agent_policy"]["parallelism_status"], "complete");
    assert_eq!(task["agent_policy"]["roles"][0]["role"], "primary_path");
    assert_eq!(task["agent_policy"]["roles"][1]["role"], "challenge_edge");
    assert_ne!(
        task["agent_policy"]["roles"][0]["agent_run_id"],
        task["agent_policy"]["roles"][1]["agent_run_id"]
    );
}

#[test]
fn agent_policy_clamps_advanced_agent_count_to_three() {
    let flow = Flow {
        agent_count: Some(7),
        ..flow_for_test()
    };

    let policy = agent_policy(&flow, &run_for_test());

    assert_eq!(policy.requested_agent_count, 7);
    assert_eq!(policy.effective_agent_count, 3);
    assert_eq!(policy.parallelism_status, ParallelismStatus::Degraded);
    assert_eq!(
        policy.degraded_reason.as_deref(),
        Some("agent_count_capped_at_three")
    );
}

#[test]
fn parent_review_result_surfaces_child_agent_degradation() {
    let flow = flow_for_test();
    let stored = StoredRun {
        run: Run {
            status: RunStatus::Done,
            agent_result: Some(0.91),
            agent_summary: Some("Primary path passed; challenge agent timed out.".to_string()),
            finished_at: Some("2026-07-26T09:25:00Z".to_string()),
            ..run_for_test()
        },
        child_results: Some(serde_json::json!([
                { "agent_run_id": "run-1-primary-path", "role": "primary_path", "status": "done", "verdict": "passed", "summary": "Checkout reached payment.", "evidence_refs": ["/artifacts/run/primary.png"] },
                { "agent_run_id": "run-1-challenge-edge", "role": "challenge_edge", "status": "timed_out", "verdict": "degraded", "degraded_reason": "deadline_exceeded" }
        ])),
        ..stored_run_for_test()
    };
    let comparison =
        inconclusive_comparison(&stored, comparison_key(&stored), "no_compatible_baseline");
    let parallelism = parallelism_review(&flow, &stored);

    let review = parent_review_result(&stored, &comparison, &parallelism);

    assert_eq!(review.verdict, ParentVerdict::Degraded);
    assert_eq!(review.recommended_action, RecommendedAction::Investigate);
    assert!(review
        .agent_outcomes
        .iter()
        .any(|outcome| outcome.role == "challenge_edge" && outcome.status == "timed_out"));
    assert!(review
        .merge_notes
        .iter()
        .any(|note| note.contains("deadline_exceeded")));
}
