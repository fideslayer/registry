use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Portable Registry-owned data exported from a Workspace.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceExport {
    /// Holds the `version` value.
    pub(crate) version: u8,
    /// Holds the `systems` value.
    pub(crate) systems: Vec<WorkspaceExportSystem>,
}

/// One System and its portable children in a workspace transfer document.
#[derive(Clone, Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceExportSystem {
    /// Holds the `name` value.
    pub(crate) name: String,
    /// Holds the `flows` value.
    pub(crate) flows: Vec<WorkspaceExportFlow>,
    /// Holds the `environments` value.
    pub(crate) environments: BTreeMap<String, WorkspaceExportEnvironment>,
}

/// Portable Flow data which excludes server-owned identifiers and timestamps.
#[derive(Clone, Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceExportFlow {
    /// Holds the `name` value.
    pub(crate) name: String,
    /// Holds the `instructions` value.
    pub(crate) instructions: String,
    /// Optional validated Mermaid source for rendering the Flow's composition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) mermaid_flowchart: Option<String>,
}

/// Portable Environment data which is scoped by its containing System.
#[derive(Clone, Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceExportEnvironment {
    /// Holds the `prompt` value.
    pub(crate) prompt: String,
}
