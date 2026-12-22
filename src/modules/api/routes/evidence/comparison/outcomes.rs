use serde::{Deserialize, Serialize};

/// Comparison verdict states used by the product API server.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonVerdict {
    /// Current run improved over baseline.
    Improved,
    /// Current run regressed against baseline.
    Regressed,
    /// Current run is meaningfully unchanged.
    Unchanged,
    /// Comparison cannot produce a confident verdict.
    Inconclusive,
}

/// Comparison completeness states used by the product API server.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ComparisonStatus {
    /// Comparison has enough evidence and compatible inputs.
    Complete,
    /// Comparison is valid but some inputs changed.
    Partial,
    /// Comparison is valid but evidence is missing.
    Degraded,
    /// Comparison cannot be made confidently.
    Inconclusive,
}

/// Reviewer action recommended by the canonical comparison.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RecommendedAction {
    /// No reviewer action is needed.
    NoAction,
    /// Reviewer should investigate changed evidence.
    Investigate,
    /// Reviewer should rerun before deciding.
    Rerun,
    /// Reviewer should block release.
    BlockRelease,
    /// Reviewer should manually review comparison context.
    ManualReview,
}
