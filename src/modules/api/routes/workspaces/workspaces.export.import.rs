use serde::{Deserialize, Serialize};

use super::WorkspaceExportSystem;

/// Typed request body accepted by the Registry-owned workspace import endpoint.
#[derive(Clone, Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImport {
    /// Semantic Version 2.0.0 of the workspace-transfer document.
    pub(crate) version: String,
    /// Holds the `systems` value.
    pub(crate) systems: Vec<WorkspaceExportSystem>,
}

/// Server-owned resources created or reused by a workspace import.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportResult {
    /// Holds the `workspace_id` value.
    pub(crate) workspace_id: String,
    /// Holds the `systems` value.
    pub(crate) systems: Vec<crate::modules::api::service::systems_route::System>,
}
