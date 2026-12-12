#[path = "api_comparison_baseline_selection_tests.rs"]
/// Verifies compatible comparison-baseline selection and its inconclusive fallback.
mod comparison_baseline_selection;
#[path = "api_comparison_missing_baseline_tests.rs"]
/// Verifies the inconclusive result when no compatible baseline exists.
mod comparison_missing_baseline;
#[path = "api_comparison_report_contract_tests.rs"]
/// Verifies comparison behavior when report-answer contracts change.
mod comparison_report_contract;
