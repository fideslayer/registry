use super::*;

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
            report_snapshots: Vec::new(),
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

#[test]
fn comparison_evidence_links_use_versioned_api_contract() {
    let current = StoredRun {
        run: Run {
            id: "run-current".to_string(),
            status: RunStatus::Done,
            finished_at: Some("2026-08-01T10:00:00Z".to_string()),
            ..run_for_test()
        },
        ..stored_run_for_test()
    };
    let baseline = StoredRun {
        run: Run {
            id: "run-baseline".to_string(),
            status: RunStatus::Done,
            finished_at: Some("2026-08-01T09:00:00Z".to_string()),
            ..run_for_test()
        },
        ..stored_run_for_test()
    };

    let comparison = run_comparison(&current, &[baseline, current.clone()]);

    assert_eq!(
        comparison.evidence_links[0].current_url.as_deref(),
        Some("/api/v1/runs/run-current/evidence")
    );
    assert_eq!(
        comparison.evidence_links[0].baseline_url.as_deref(),
        Some("/api/v1/runs/run-baseline/evidence")
    );
}
