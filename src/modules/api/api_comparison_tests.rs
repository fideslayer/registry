#[path = "comparison_tests/baseline_selection.rs"]
/// Verifies compatible comparison-baseline selection and its inconclusive fallback.
mod comparison_baseline_selection;
#[path = "comparison_tests/missing_baseline.rs"]
/// Verifies the inconclusive result when no compatible baseline exists.
mod comparison_missing_baseline;
#[path = "comparison_tests/report_contract.rs"]
/// Verifies comparison behavior when report-answer contracts change.
mod comparison_report_contract;
