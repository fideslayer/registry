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

/// A Registry-owned reason an import plan cannot be approved.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanBlocker {
    /// Holds the `code` value.
    code: String,
    /// Holds the `message` value.
    message: String,
    /// Holds the `resource_type` value.
    resource_type: String,
    /// Holds the `resource_key` value.
    resource_key: String,
}

/// Registry-owned preview awaiting an explicit decision.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlan {
    /// Holds the `plan_id` value.
    pub(crate) plan_id: String,
    /// Holds the `workspace_id` value.
    workspace_id: String,
    /// Holds the `status` value.
    status: String,
    /// Holds the `valid` value.
    pub(super) valid: bool,
    /// Holds the `summary` value.
    summary: WorkspaceImportPlanSummary,
    /// Holds the `systems` value.
    systems: Vec<WorkspaceImportPlanSystem>,
    /// Holds the `flows` value.
    flows: Vec<WorkspaceImportPlanFlow>,
    /// Holds the `environments` value.
    environments: Vec<WorkspaceImportPlanEnvironment>,
    /// Holds the `blockers` value.
    blockers: Vec<WorkspaceImportPlanBlocker>,
}

/// Persisted import document and state fingerprint for a pending plan.
pub(super) struct StoredWorkspaceImportPlan {
    /// Holds the `document` value.
    pub(super) document: WorkspaceImport,
    /// Holds the `fingerprint` value.
    pub(super) fingerprint: String,
    /// Holds the `status` value.
    pub(super) status: String,
}

/// Plans and persists a Registry-owned workspace import without applying resources.
#[utoipa::path(
    post,
    path = "/api/v1/workspaces/{workspace_id}/import/plan",
    params(("workspace_id" = String, Path, description = "Destination workspace identifier")),
    request_body = WorkspaceImport,
    responses((status = 200, description = "Persisted Registry-owned workspace import plan", body = WorkspaceImportPlan))
)]
pub(crate) async fn plan_workspace_import(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
    Json(request): Json<WorkspaceImport>,
) -> Result<Json<WorkspaceImportPlan>, ApiError> {
    require_workspace_membership(&state, &headers, &workspace_id).await?;
    let (mut plan, fingerprint) = build_workspace_import_plan(&state, &workspace_id, &request)?;
    let plan_id = uuid::Uuid::new_v4().to_string();
    plan.plan_id.clone_from(&plan_id);
    persist_plan(&state, &plan_id, &workspace_id, &request, &fingerprint)?;
    Ok(Json(plan))
}

include!("build_workspace_import_plan.rs");
include!("persist_workspace_import_plan.rs");
