use std::{collections::BTreeMap, sync::Arc};

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use serde::{Deserialize, Serialize};

use crate::modules::api::service::systems_route::System;
use crate::modules::api::service::{
    can_view_system, load_environment_settings, load_flows, require_workspace_membership,
    systems_repository::load_systems_for_workspace, ApiError, AppState, DeploymentEnvironment,
    Flow,
};

/// Portable Registry-owned data exported from a Workspace.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceExport {
    /// Holds the `version` value.
    version: u8,
    /// Holds the `systems` value.
    systems: Vec<WorkspaceExportSystem>,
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
    /// Holds the `skill` value.
    pub(crate) skill: String,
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

/// Typed request body accepted by the Registry-owned workspace import endpoint.
#[derive(Clone, Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImport {
    /// Holds the `version` value.
    pub(crate) version: u8,
    /// Holds the `systems` value.
    pub(crate) systems: Vec<WorkspaceExportSystem>,
}

/// Server-owned resources created or reused by a workspace import.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportResult {
    /// Holds the `workspace_id` value.
    pub(crate) workspace_id: String,
    /// Holds the `systems` value.
    pub(crate) systems: Vec<System>,
}
