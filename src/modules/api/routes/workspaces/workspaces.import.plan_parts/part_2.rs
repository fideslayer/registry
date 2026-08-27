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

include!("../build_workspace_import_plan.rs");
include!("../persist_workspace_import_plan.rs");
