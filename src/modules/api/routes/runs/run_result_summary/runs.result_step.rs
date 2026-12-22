use serde::{Deserialize, Serialize};

#[path = "runs.summary_span.rs"]
/// Defines the phrases of an agent summary and their evidence.
mod summary_span;
pub use summary_span::AgentSummarySpan;

/// Outcome of one verification step that a local agent reports.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum StepStatus {
    /// The step passed.
    Passed,
    /// The step failed.
    Failed,
    /// The step was skipped.
    Skipped,
}

/// One verification step result submitted by a local agent for a Run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct RunStepResult {
    /// Stable identifier of the step.
    pub(crate) key: String,
    /// Outcome of the step.
    pub(crate) status: StepStatus,
    /// Wall-clock duration of the step in milliseconds.
    pub(crate) duration_ms: Option<u64>,
    /// Free-text note about the step.
    pub(crate) note: Option<String>,
    /// Evidence references that support the step outcome.
    #[serde(default)]
    pub(crate) evidence: Vec<String>,
    /// Kind of each evidence reference; `text` also counts a non-empty note.
    #[serde(default)]
    pub(crate) evidence_kinds: Vec<crate::modules::api::service::EvidenceKind>,
}

/// Usage that a local agent reports about its own Run; each counter is optional.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct RunUsage {
    /// Tool calls the agent made during the Run.
    #[schema(minimum = 0)]
    pub(crate) tool_calls: Option<i64>,
    /// Tokens the agent used during the Run.
    #[schema(minimum = 0)]
    pub(crate) tokens: Option<i64>,
    /// Input tokens the agent sent during the Run.
    #[schema(minimum = 0)]
    pub(crate) tokens_in: Option<i64>,
    /// Output tokens the agent received during the Run.
    #[schema(minimum = 0)]
    pub(crate) tokens_out: Option<i64>,
}

/// Largest usage counter a local agent may report.
const MAX_USAGE_COUNT: i64 = 1_000_000_000;

impl RunUsage {
    /// Every counter, in struct field order.
    pub(crate) const fn counts(&self) -> [Option<i64>; 4] {
        [self.tool_calls, self.tokens, self.tokens_in, self.tokens_out]
    }

    /// Returns true when every reported counter is zero or more.
    pub(crate) fn has_non_negative_counts(&self) -> bool {
        self.counts()
            .into_iter()
            .flatten()
            .all(|count| count >= 0)
    }

    /// Returns true when every reported counter is at most `MAX_USAGE_COUNT`.
    pub(crate) fn has_counts_within_limit(&self) -> bool {
        self.counts()
            .into_iter()
            .flatten()
            .all(|count| count <= MAX_USAGE_COUNT)
    }
}
