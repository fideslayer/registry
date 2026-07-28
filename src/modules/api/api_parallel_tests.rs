use super::*;

#[test]
fn startup_task_defaults_to_two_bounded_role_distinct_agents() {
    let flow = flow_for_test();
    let run = run_for_test();

    let task = startup_task(&flow, &run);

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

#[test]
fn comparison_selects_latest_completed_prior_run_with_same_key() {
    let current = StoredRun {
        run: Run {
            id: "run-current".to_string(),
            status: RunStatus::Done,
            agent_result: Some(0.9),
            created_at: "2026-07-26T09:20:00Z".to_string(),
            finished_at: Some("2026-07-26T09:25:00Z".to_string()),
            ..run_for_test()
        },
        manager_last_result: Some(comparison_result_for_test()),
        ..stored_run_for_test()
    };
    let older_baseline = StoredRun {
        run: Run {
            id: "run-older".to_string(),
            status: RunStatus::Done,
            agent_result: Some(0.7),
            created_at: "2026-07-26T09:00:00Z".to_string(),
            finished_at: Some("2026-07-26T09:05:00Z".to_string()),
            ..run_for_test()
        },
        manager_last_result: Some(comparison_result_for_test()),
        ..stored_run_for_test()
    };
    let latest_baseline = StoredRun {
        run: Run {
            id: "run-latest".to_string(),
            status: RunStatus::Failed,
            agent_result: Some(0.0),
            created_at: "2026-07-26T09:10:00Z".to_string(),
            finished_at: Some("2026-07-26T09:15:00Z".to_string()),
            ..run_for_test()
        },
        manager_last_result: Some(comparison_result_for_test()),
        ..stored_run_for_test()
    };
    let different_flow = StoredRun {
        run: Run {
            id: "run-other-flow".to_string(),
            flow_id: "flow-other".to_string(),
            status: RunStatus::Done,
            agent_result: Some(1.0),
            finished_at: Some("2026-07-26T09:24:00Z".to_string()),
            ..run_for_test()
        },
        ..stored_run_for_test()
    };

    let comparison = run_comparison(
        &current,
        &[
            older_baseline,
            latest_baseline,
            different_flow,
            current.clone(),
        ],
    );

    assert_eq!(comparison.baseline_run_id.as_deref(), Some("run-latest"));
    assert_eq!(comparison.verdict, ComparisonVerdict::Improved);
    assert_eq!(comparison.comparison_status, ComparisonStatus::Complete);
    assert_eq!(comparison.recommended_action, RecommendedAction::NoAction);
}

#[test]
fn comparison_is_inconclusive_without_compatible_baseline() {
    let current = StoredRun {
        run: Run {
            id: "run-current".to_string(),
            status: RunStatus::Done,
            agent_result: Some(0.9),
            finished_at: Some("2026-07-26T09:25:00Z".to_string()),
            ..run_for_test()
        },
        ..stored_run_for_test()
    };

    let comparison = run_comparison(&current, std::slice::from_ref(&current));

    assert_eq!(comparison.baseline_run_id, None);
    assert_eq!(comparison.verdict, ComparisonVerdict::Inconclusive);
    assert_eq!(comparison.comparison_status, ComparisonStatus::Inconclusive);
    assert_eq!(comparison.reason.as_deref(), Some("no_compatible_baseline"));
    assert_eq!(
        comparison.recommended_action,
        RecommendedAction::ManualReview
    );
}

#[test]
fn comparison_marks_changed_report_questions_partial() {
    let current = StoredRun {
        run: Run {
            id: "run-current".to_string(),
            status: RunStatus::Done,
            agent_result: Some(0.8),
            report_answers: Some(serde_json::json!({ "checkout_works": { "value": true } })),
            finished_at: Some("2026-07-26T09:25:00Z".to_string()),
            ..run_for_test()
        },
        ..stored_run_for_test()
    };
    let baseline = StoredRun {
        run: Run {
            id: "run-baseline".to_string(),
            status: RunStatus::Done,
            agent_result: Some(0.8),
            report_answers: Some(serde_json::json!({ "login_works": { "value": true } })),
            finished_at: Some("2026-07-26T09:15:00Z".to_string()),
            ..run_for_test()
        },
        ..stored_run_for_test()
    };

    let comparison = run_comparison(&current, &[baseline, current.clone()]);

    assert_eq!(comparison.comparison_status, ComparisonStatus::Partial);
    assert_eq!(
        comparison.reason.as_deref(),
        Some("report_questions_changed")
    );
    assert!(comparison
        .meaningful_changes
        .iter()
        .any(|change| change.change_type == "report_answers"));
}
