use serde::{Deserialize, Serialize};

/// Run trigger sources used by the product API server.
#[derive(Debug, Copy, Clone, Default, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RunTrigger {
    /// User-started run.
    #[default]
    Manual,
}

/// Review decision states used by the product API server.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReviewDecision {
    /// Pass state for this API enum.
    Pass,
    /// Block state for this API enum.
    Block,
    /// Exception state for this API enum.
    Exception,
}

#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
/// Who recorded a review decision on a Run.
pub enum ReviewerKind {
    /// An agent, or any token-based caller.
    Agent,
    /// A person signed in to the product.
    Human,
}
