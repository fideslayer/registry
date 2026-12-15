use super::super::*;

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
