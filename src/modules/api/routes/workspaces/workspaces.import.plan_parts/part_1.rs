use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use chrono::Utc;
use sea_query::{Alias, Expr, ExprTrait, Query};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::export::WorkspaceImport;
use super::import::{prepare_import, validate_import_version};
use crate::modules::api::service::{
    load_environment_settings, require_workspace_membership,
    systems_repository::load_system_by_workspace_and_name, ApiError, AppState,
};

/// Action Registry would take for one imported resource.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum WorkspaceImportPlanAction {
    /// Represents the `Create` case.
    Create,
    /// Represents the `Reuse` case.
    Reuse,
    /// Represents the `Update` case.
    Update,
    /// Represents the `Unchanged` case.
    Unchanged,
    /// Represents the `Conflict` case.
    Conflict,
}

/// Counts of actions in a workspace import plan.
#[derive(Clone, Debug, Default, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanSummary {
    /// Holds the `systems_create` value.
    systems_create: usize,
    /// Holds the `systems_reuse` value.
    systems_reuse: usize,
    /// Holds the `flows_create` value.
    flows_create: usize,
    /// Holds the `environments_create` value.
    environments_create: usize,
    /// Holds the `environments_update` value.
    environments_update: usize,
    /// Holds the `environments_unchanged` value.
    environments_unchanged: usize,
    /// Holds the `conflicts` value.
    conflicts: usize,
}

/// Planned action for one imported System.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanSystem {
    /// Holds the `name` value.
    name: String,
    /// Holds the `action` value.
    action: WorkspaceImportPlanAction,
}

/// Planned action and proposed content for one imported Flow.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanFlow {
    /// Holds the `system` value.
    system: String,
    /// Holds the `name` value.
    name: String,
    /// Holds the `skill` value.
    skill: String,
    /// Holds the `action` value.
    action: WorkspaceImportPlanAction,
}

/// Planned before/after values for one imported Environment.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanEnvironment {
    /// Holds the `system` value.
    system: String,
    /// Holds the `key` value.
    key: String,
    /// Holds the `current_system` value.
    current_system: Option<String>,
    /// Holds the `current_prompt` value.
    current_prompt: Option<String>,
    /// Holds the `proposed_prompt` value.
    proposed_prompt: String,
    /// Holds the `action` value.
    action: WorkspaceImportPlanAction,
}
