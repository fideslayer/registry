#[path = "baseline_selection.rs"]
/// Verifies compatible comparison-baseline selection and its inconclusive fallback.
mod comparison_baseline_selection;
#[path = "missing_baseline.rs"]
/// Verifies the inconclusive result when no compatible baseline exists.
mod comparison_missing_baseline;
#[path = "report_contract.rs"]
/// Verifies comparison behavior when report-answer contracts change.
mod comparison_report_contract;
