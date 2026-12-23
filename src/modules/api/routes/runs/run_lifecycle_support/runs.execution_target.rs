use serde::{Deserialize, Serialize};

/// Agent execution layers for a Run. These are independent of the deployment
/// environment that identifies the application target under test.
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum RunExecutionTarget {
    /// Hand the Run to the user's own local agent, such as Claude Code or Codex.
    /// Registry records this selection but never launches or manages that agent.
    LocalAgent,
    /// Run through `FidesLayer`'s configured managed runtime.
    Remote,
}
