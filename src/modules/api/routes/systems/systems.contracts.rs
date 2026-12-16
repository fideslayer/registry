use serde::{Deserialize, Serialize};

#[path = "systems.approval_scope.rs"]
/// Defines the approval scope contract.
mod approval_scope;
pub(crate) use approval_scope::ApprovalScope;

#[path = "systems.contracts.validation.rs"]
/// Validates the System request contracts.
mod validation;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Defines the `CreateSystemRequest` internal type.
pub(crate) struct CreateSystemRequest {
    /// Holds the `name` value.
    pub(crate) name: String,
    /// Holds the `workspace_id` value.
    pub(crate) workspace_id: String,
    /// Approval scope. Omit for `head_commit`.
    #[serde(default)]
    #[schema(value_type = Option<ApprovalScope>)]
    pub(crate) approval_scope: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Defines the `UpdateSystemRequest` internal type.
pub(crate) struct UpdateSystemRequest {
    /// Holds the `name` value.
    pub(crate) name: String,
    /// PR gate rule. Omit to keep the current rule.
    #[serde(default)]
    pub(crate) pr_gate_approval: Option<PrGateApproval>,
    /// Approval scope. Omit to keep the current scope.
    #[serde(default)]
    #[schema(value_type = Option<ApprovalScope>)]
    pub(crate) approval_scope: Option<String>,
    /// PR gate enforcement. `false` approves every pull request without a run. Omit to keep the current value.
    #[serde(default)]
    pub(crate) pr_gate_enforcement: Option<bool>,
    /// Plan approval. Omit to keep the current value.
    #[serde(default)]
    pub(crate) plan_approval: Option<PlanApproval>,
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
/// Whether a PR gate passes on the agent's result alone or needs a human review.
pub(crate) enum PrGateApproval {
    /// The newest Done run with a Pass or Exception review is enough.
    #[default]
    AgentResult,
    /// The review must come from a person.
    HumanReview,
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
/// Who approves a System's test plan before its Runs are created.
pub(crate) enum PlanApproval {
    /// The agent approves its own plan, and that approval creates the Runs.
    #[default]
    Agent,
    /// Coming soon. A person approves the plan. The API refuses this value until reviewer identity exists.
    Person,
}

#[derive(Clone, Debug, Serialize, utoipa::ToSchema)]
/// Defines the `System` internal type.
pub(crate) struct System {
    /// Holds the `id` value.
    pub(crate) id: String,
    /// Holds the `name` value.
    pub(crate) name: String,
    /// Holds the `workspace_id` value.
    pub(crate) workspace_id: String,
    /// PR gate rule for this System.
    pub(crate) pr_gate_approval: PrGateApproval,
    /// Approval scope for this System.
    pub(crate) approval_scope: ApprovalScope,
    /// When `false`, the PR gate approves every pull request without a run.
    pub(crate) pr_gate_enforcement: bool,
    /// Who approves this System's test plans before their Runs are created.
    pub(crate) plan_approval: PlanApproval,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
/// Defines the `ListSystemsQuery` internal type.
pub(crate) struct ListSystemsQuery {
    /// Holds the `workspace_id` value.
    pub(crate) workspace_id: Option<String>,
}
