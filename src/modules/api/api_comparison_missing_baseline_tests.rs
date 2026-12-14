use super::super::*;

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
