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
    Create,
    Reuse,
    Update,
    Unchanged,
    Conflict,
}

/// Counts of actions in a workspace import plan.
#[derive(Clone, Debug, Default, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanSummary {
    systems_create: usize,
    systems_reuse: usize,
    flows_create: usize,
    environments_create: usize,
    environments_update: usize,
    environments_unchanged: usize,
    conflicts: usize,
}

/// Planned action for one imported System.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanSystem {
    name: String,
    action: WorkspaceImportPlanAction,
}

/// Planned action and proposed content for one imported Flow.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanFlow {
    system: String,
    name: String,
    skill: String,
    action: WorkspaceImportPlanAction,
}

/// Planned before/after values for one imported Environment.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanEnvironment {
    system: String,
    key: String,
    current_system: Option<String>,
    current_prompt: Option<String>,
    proposed_prompt: String,
    action: WorkspaceImportPlanAction,
}

/// A Registry-owned reason an import plan cannot be approved.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlanBlocker {
    code: String,
    message: String,
    resource_type: String,
    resource_key: String,
}

/// Registry-owned preview awaiting an explicit decision.
#[derive(Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
pub(crate) struct WorkspaceImportPlan {
    pub(crate) plan_id: String,
    workspace_id: String,
    status: String,
    pub(super) valid: bool,
    summary: WorkspaceImportPlanSummary,
    systems: Vec<WorkspaceImportPlanSystem>,
    flows: Vec<WorkspaceImportPlanFlow>,
    environments: Vec<WorkspaceImportPlanEnvironment>,
    blockers: Vec<WorkspaceImportPlanBlocker>,
}

/// Persisted import document and state fingerprint for a pending plan.
pub(super) struct StoredWorkspaceImportPlan {
    pub(super) document: WorkspaceImport,
    pub(super) fingerprint: String,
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
