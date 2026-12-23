use serde::{Deserialize, Serialize};

/// Kind of evidence a step can attach.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    /// An image of the result: UI, email or document.
    Screenshot,
    /// Output of a build.
    BuildLog,
    /// Output summary of a test run.
    TestSummary,
    /// Request, HTTP status and response body of an API or curl step.
    HttpExchange,
    /// A self-reported note. Weak evidence.
    Text,
}

/// Evidence a Flow requires from one step. Steps without it cannot pass.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
pub struct EvidenceRequirement {
    /// Key of the step.
    pub step_key: String,
    /// Kind of evidence the step must attach.
    pub kind: EvidenceKind,
}
