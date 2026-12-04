use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Defines the `CreateSystemRequest` internal type.
pub(crate) struct CreateSystemRequest {
    /// Holds the `name` value.
    pub(crate) name: String,
    /// Holds the `workspace_id` value.
    pub(crate) workspace_id: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Defines the `UpdateSystemRequest` internal type.
pub(crate) struct UpdateSystemRequest {
    /// Holds the `name` value.
    pub(crate) name: String,
    /// PR gate rule. Omit to keep the current rule.
    #[serde(default)]
    pub(crate) pr_gate_approval: Option<PrGateApproval>,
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
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
#[into_params(parameter_in = Query)]
/// Defines the `ListSystemsQuery` internal type.
pub(crate) struct ListSystemsQuery {
    /// Holds the `workspace_id` value.
    pub(crate) workspace_id: Option<String>,
}

impl PrGateApproval {
    /// Refuses `human_review` until Auth Service returns the principal kind (#290).
    pub(crate) fn refuse_human_review(approval: Option<Self>) -> Result<(), crate::modules::api::service::ApiError> {
        if matches!(approval, Some(Self::HumanReview)) {
            return Err(crate::modules::api::service::ApiError::UnprocessableEntity(
                "human_review needs reviewer identity, see #290".to_string(),
            ));
        }
        Ok(())
    }
}
