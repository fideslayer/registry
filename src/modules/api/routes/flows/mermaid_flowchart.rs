use serde::{Deserialize, Serialize};

/// Safe Mermaid flowchart source that documents a Flow.
///
/// Prefer horizontal Mermaid flowcharts: `flowchart LR` (left to right) or
/// `flowchart RL` (right to left), rather than TD/TB/BT, for readable Flow-page diagrams.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize, utoipa::ToSchema)]
#[serde(transparent)]
pub(crate) struct MermaidFlowchart(pub(crate) String);

impl std::ops::Deref for MermaidFlowchart {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<String> for MermaidFlowchart {
    fn from(source: String) -> Self {
        Self(source)
    }
}

#[cfg(test)]
#[path = "mermaid_flowchart_tests.rs"]
mod tests;
