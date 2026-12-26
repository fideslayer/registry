use serde::{Deserialize, Serialize};

/// What part of the product a changed file belongs to.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ChangeKind {
    /// Application source code.
    Code,
    /// Dependency manifests and lockfiles.
    Dependencies,
    /// Look and UI: styles, components, assets.
    LookUi,
    /// Email templates and mail sending.
    Email,
    /// Image build, workflows, deploy and infrastructure files.
    BuildDeploy,
    /// Runtime and tool configuration.
    Config,
    /// Documentation only.
    Docs,
}

/// How the plan treats one changed area.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PlanDecision {
    /// A Flow covers the area.
    Covered,
    /// No Flow covers the area yet.
    Uncovered,
    /// A person or agent recorded that no check applies.
    NotApplicable,
}

/// State of a Flow that the agent drafted for an uncovered area.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProposedFlowState {
    /// Drafted, not accepted yet.
    Draft,
    /// Accepted: the area is covered by this Flow.
    Accepted,
}

/// A Flow drafted for an uncovered area.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
pub struct ProposedFlow {
    /// Id of the drafted Flow.
    pub flow_id: String,
    /// Name of the drafted Flow.
    pub name: String,
    /// Draft or accepted.
    pub state: ProposedFlowState,
}

/// One changed area of a pull request and the check that covers it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
pub struct PlanArea {
    /// Stable id of the area inside the plan.
    pub id: String,
    /// Kind of change.
    pub kind: ChangeKind,
    /// Short human title, for example "Invite email look".
    pub title: String,
    /// Every changed file that belongs to the area.
    pub files: Vec<String>,
    /// Flow that covers the area; null when uncovered.
    pub flow_id: Option<String>,
    /// Name of that Flow, filled by the server.
    pub flow_name: Option<String>,
    /// Covered, uncovered or not applicable.
    pub decision: PlanDecision,
    /// Why no check applies; set only for `not_applicable`.
    pub not_applicable_reason: Option<String>,
    /// Flow drafted for this area, if any.
    pub proposed_flow: Option<ProposedFlow>,
    /// Files the test must produce and upload.
    #[serde(default)]
    pub artifacts: Vec<crate::modules::api::service::PlannedArtifact>,
}

/// Whether the plan is still being written or is approved.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PlanStatus {
    /// The agent is still writing the plan (PLANNING).
    Planning,
    /// The plan is approved and the Run may continue.
    Approved,
}

/// The plan saved for a Run: every changed area and its covering Flow.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
pub struct RunPlan {
    /// Planning or approved.
    pub status: PlanStatus,
    /// `agent` or `human`; null while planning.
    pub approved_by_kind: Option<String>,
    /// When the plan was saved.
    pub created_at: String,
    /// Changed areas of the pull request.
    pub areas: Vec<PlanArea>,
}
