use serde::{Deserialize, Serialize};

/// Why an earlier Go missed a gap.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum MissCause {
    /// No Flow covered the area.
    NoFlow,
    /// A Flow existed but the plan skipped the area.
    PlanSkippedArea,
    /// The step ran but its evidence was too weak.
    WeakEvidence,
    /// A reviewer passed the Run without evidence.
    ReviewerPassedWithoutEvidence,
    /// The check cannot see the problem, for example browser render versus a real mail client.
    CheckBlind,
}

/// Kind of improvement a miss report offers.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ImprovementKind {
    /// Draft a new Flow for the area.
    AddFlow,
    /// Require a stronger evidence kind on a step.
    EvidenceRule,
    /// Make the plan list the area.
    PlanRule,
    /// Make the reviewer require evidence.
    ReviewerRule,
}

/// Whether the user applied an improvement.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ImprovementState {
    /// Offered, not applied.
    Offered,
    /// Applied to the System.
    Applied,
}

/// One improvement the user can apply.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
pub struct Improvement {
    /// Id inside the report.
    pub id: String,
    /// Kind of improvement.
    pub kind: ImprovementKind,
    /// Short title, for example "Add Flow: Email renders in Gmail".
    pub title: String,
    /// What applying it changes.
    pub detail: String,
    /// Offered or applied.
    pub state: ImprovementState,
}

