use serde::{Deserialize, Serialize};

/// Evidence that supports a phrase of the agent summary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SummaryEvidenceRef {
    /// A step of the Run, by its key.
    Step {
        /// Key of a step submitted with the result.
        step_key: String,
    },
    /// A stored artifact, such as a screenshot.
    Artifact {
        /// Artifact identifier.
        artifact_id: String,
    },
    /// A time range of a video artifact.
    Video {
        /// Video artifact identifier.
        artifact_id: String,
        /// Start of the range in milliseconds.
        start_ms: u64,
        /// End of the range in milliseconds. At least `start_ms`.
        end_ms: u64,
    },
    /// A line range of a log artifact.
    Log {
        /// Log artifact identifier.
        artifact_id: String,
        /// First line, counted from 1.
        #[schema(minimum = 1)]
        start_line: u64,
        /// Last line. At least `start_line`.
        end_line: u64,
    },
}

/// One phrase of the agent summary and the evidence behind it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct AgentSummarySpan {
    /// The phrase. Joined in order, the spans form the summary text.
    pub(crate) text: String,
    /// Flow that the phrase is about. Null when it concerns the whole Run.
    pub(crate) flow_id: Option<String>,
    /// Evidence of any kind that supports the phrase. Empty for plain text.
    #[serde(default)]
    pub(crate) evidence: Vec<SummaryEvidenceRef>,
}

impl AgentSummarySpan {
    /// Largest number of spans a local agent may submit in one summary.
    pub(crate) const MAX_SPANS: usize = 50;
    /// Largest number of characters in the text of one span.
    pub(crate) const MAX_TEXT_CHARS: usize = 2_000;
    /// Largest number of evidence references on one span.
    pub(crate) const MAX_EVIDENCE: usize = 20;

    /// Checks the whole summary: its span count and each span against the step keys and the Run's flow.
    pub(crate) fn list_is_valid(spans: &[Self], step_keys: &[&str], run_flow_id: &str) -> bool {
        spans.len() <= Self::MAX_SPANS
            && spans.iter().all(|span| span.is_valid(step_keys, run_flow_id))
    }

    /// Checks one span against the step keys and the flow of the same submitted result.
    pub(crate) fn is_valid(&self, step_keys: &[&str], run_flow_id: &str) -> bool {
        !self.text.trim().is_empty()
            && self.text.chars().count() <= Self::MAX_TEXT_CHARS
            && self.flow_id.as_deref().is_none_or(|flow_id| flow_id == run_flow_id)
            && self.evidence.len() <= Self::MAX_EVIDENCE
            && self.evidence.iter().all(|reference| match reference {
                SummaryEvidenceRef::Step { step_key } => step_keys.contains(&step_key.as_str()),
                SummaryEvidenceRef::Artifact { artifact_id } => !artifact_id.trim().is_empty(),
                SummaryEvidenceRef::Video { artifact_id, start_ms, end_ms } => {
                    !artifact_id.trim().is_empty() && start_ms <= end_ms
                }
                SummaryEvidenceRef::Log { artifact_id, start_line, end_line } => {
                    !artifact_id.trim().is_empty() && (1..=*end_line).contains(start_line)
                }
            })
    }
}
