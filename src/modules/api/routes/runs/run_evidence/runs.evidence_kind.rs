use serde::{Deserialize, Serialize};

/// Kind of evidence a step can attach.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    /// An image of the result: UI, email or document.
    Screenshot,
    /// A screen recording of a flow.
    Video,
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

/// Kind of artifact a plan can ask for.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PlannedArtifactKind {
    /// An image of the result.
    Screenshot,
    /// A screen recording of the whole flow.
    Video,
    /// Output of a build.
    BuildLog,
    /// Output summary of a test run.
    TestSummary,
}

impl PlannedArtifactKind {
    /// The upload `kind` value.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Screenshot => "screenshot",
            Self::Video => "video",
            Self::BuildLog => "build_log",
            Self::TestSummary => "test_summary",
        }
    }
}

/// A file the test must produce, upload and cite from a step.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
pub struct PlannedArtifact {
    /// Key of the step that cites the file.
    pub step_key: String,
    /// Kind of the file.
    pub kind: PlannedArtifactKind,
    /// What the file shows; the upload `name` must equal it.
    pub title: String,
}
