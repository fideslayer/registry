#[path = "outcomes.rs"]
/// Provides comparison outcome contracts.
mod outcomes;
#[path = "context.rs"]
/// Provides comparison context contracts.
mod context;
#[path = "details.rs"]
/// Provides comparison change and evidence contracts.
mod details;
#[path = "result.rs"]
/// Provides the aggregate comparison result contract.
mod result;

pub(crate) use context::{BaselineSelection, ComparisonKey, ComparisonRunSummary};
pub(crate) use details::{ComparisonEvidenceLink, MeaningfulChange};
pub(crate) use outcomes::{ComparisonStatus, ComparisonVerdict, RecommendedAction};
pub(crate) use result::RunComparison;
