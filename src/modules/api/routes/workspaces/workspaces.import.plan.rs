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

/// Builds the authoritative diff and a stable fingerprint without persistence.
pub(super) fn build_workspace_import_plan(
    state: &AppState,
    workspace_id: &str,
    request: &WorkspaceImport,
) -> Result<(WorkspaceImportPlan, String), ApiError> {
    validate_import_version(request.version)?;
    let prepared = prepare_import(state, workspace_id, request.systems.clone())?;
    let existing_environments = state.with_db(load_environment_settings)?.environments;
    let mut summary = WorkspaceImportPlanSummary::default();
    let mut systems = Vec::with_capacity(prepared.len());
    let mut flows = Vec::new();
    let mut environments = Vec::new();
    let mut blockers = Vec::new();

    for (system, system_data) in prepared {
        let exists =
            load_system_by_workspace_and_name(state, workspace_id, &system.name)?.is_some();
        let system_action = if exists {
            summary.systems_reuse += 1;
            WorkspaceImportPlanAction::Reuse
        } else {
            summary.systems_create += 1;
            WorkspaceImportPlanAction::Create
        };
        systems.push(WorkspaceImportPlanSystem {
            name: system.name.clone(),
            action: system_action,
        });
        summary.flows_create += system_data.flows.len();
        flows.extend(
            system_data
                .flows
                .into_iter()
                .map(|flow| WorkspaceImportPlanFlow {
                    system: system.name.clone(),
                    name: flow.name,
                    skill: flow.skill,
                    action: WorkspaceImportPlanAction::Create,
                }),
        );

        for proposed in system_data.environments {
            let key = proposed.reference.key().as_str().to_string();
            let current = existing_environments
                .iter()
                .find(|environment| environment.reference.key() == proposed.reference.key());
            let action = match current {
                None => {
                    summary.environments_create += 1;
                    WorkspaceImportPlanAction::Create
                }
                Some(existing)
                    if existing.reference.system_id() != proposed.reference.system_id() =>
                {
                    summary.conflicts += 1;
                    blockers.push(environment_blocker(
                        &key,
                        &system.name,
                        existing.system_name.as_deref(),
                    ));
                    WorkspaceImportPlanAction::Conflict
                }
                Some(existing) if existing.prompt == proposed.prompt => {
                    summary.environments_unchanged += 1;
                    WorkspaceImportPlanAction::Unchanged
                }
                Some(_) => {
                    summary.environments_update += 1;
                    WorkspaceImportPlanAction::Update
                }
            };
            environments.push(WorkspaceImportPlanEnvironment {
                system: system.name.clone(),
                key,
                current_system: current.and_then(|value| value.system_name.clone()),
                current_prompt: current.map(|value| value.prompt.clone()),
                proposed_prompt: proposed.prompt,
                action,
            });
        }
    }

    let mut plan = WorkspaceImportPlan {
        plan_id: String::new(),
        workspace_id: workspace_id.to_string(),
        status: "pending".to_string(),
        valid: blockers.is_empty(),
        summary,
        systems,
        flows,
        environments,
        blockers,
    };
    let fingerprint = plan_fingerprint(&plan)?;
    plan.plan_id = String::new();
    Ok((plan, fingerprint))
}

fn environment_blocker(
    key: &str,
    proposed_system: &str,
    current_system: Option<&str>,
) -> WorkspaceImportPlanBlocker {
    let current_system = current_system.unwrap_or("another System");
    WorkspaceImportPlanBlocker {
        code: "environment_ownership_conflict".to_string(),
        message: format!(
            "Environment '{key}' belongs to '{current_system}', not '{proposed_system}'"
        ),
        resource_type: "environment".to_string(),
        resource_key: key.to_string(),
    }
}

fn plan_fingerprint(plan: &WorkspaceImportPlan) -> Result<String, ApiError> {
    let encoded = serde_json::to_vec(plan)?;
    Ok(hex::encode(Sha256::digest(encoded)))
}

fn persist_plan(
    state: &AppState,
    plan_id: &str,
    workspace_id: &str,
    document: &WorkspaceImport,
    fingerprint: &str,
) -> Result<(), ApiError> {
    let plan_id = uuid::Uuid::parse_str(plan_id)
        .map_err(|error| ApiError::Configuration(format!("invalid generated plan ID: {error}")))?;
    let document = serde_json::to_string(document)?;
    state.with_db(move |db| {
        crate::modules::api::query::execute(
            db,
            Query::insert()
                .into_table(Alias::new("workspace_import_plans"))
                .columns([
                    Alias::new("id"),
                    Alias::new("workspace_id"),
                    Alias::new("document"),
                    Alias::new("fingerprint"),
                    Alias::new("status"),
                ])
                .values_panic([
                    plan_id.into(),
                    workspace_id.into(),
                    Expr::val(document)
                        .cast_as(Alias::new("text"))
                        .cast_as(Alias::new("jsonb")),
                    fingerprint.into(),
                    "pending".into(),
                ])
                .to_owned(),
        )?;
        Ok(())
    })
}

pub(super) fn load_plan(
    state: &AppState,
    plan_id: &str,
    workspace_id: &str,
) -> Result<StoredWorkspaceImportPlan, ApiError> {
    let plan_id = uuid::Uuid::parse_str(plan_id).map_err(|_parse_error| ApiError::NotFound)?;
    state.with_db(move |db| {
        let row = crate::modules::api::query::query_optional(
            db,
            Query::select()
                .expr_as(
                    Expr::col(Alias::new("document")).cast_as(Alias::new("text")),
                    Alias::new("document"),
                )
                .columns([Alias::new("fingerprint"), Alias::new("status")])
                .from(Alias::new("workspace_import_plans"))
                .and_where(Expr::col(Alias::new("id")).eq(plan_id))
                .and_where(Expr::col(Alias::new("workspace_id")).eq(workspace_id))
                .to_owned(),
            |row| {
                Ok((
                    row.try_get::<_, String>("document")?,
                    row.try_get("fingerprint")?,
                    row.try_get("status")?,
                ))
            },
        )?
        .ok_or(ApiError::NotFound)?;
        Ok(StoredWorkspaceImportPlan {
            document: serde_json::from_str(&row.0)?,
            fingerprint: row.1,
            status: row.2,
        })
    })
}

pub(super) fn transition_plan(
    state: &AppState,
    plan_id: &str,
    workspace_id: &str,
    from: &str,
    to: &str,
) -> Result<(), ApiError> {
    let plan_id = uuid::Uuid::parse_str(plan_id).map_err(|_parse_error| ApiError::NotFound)?;
    let decided_at = matches!(to, "applied" | "denied").then(|| Utc::now().to_rfc3339());
    let updated = state.with_db(move |db| {
        let mut statement = Query::update();
        statement
            .table(Alias::new("workspace_import_plans"))
            .value(Alias::new("status"), to)
            .and_where(Expr::col(Alias::new("id")).eq(plan_id))
            .and_where(Expr::col(Alias::new("workspace_id")).eq(workspace_id))
            .and_where(Expr::col(Alias::new("status")).eq(from));
        if let Some(decided_at) = decided_at {
            statement.value(
                Alias::new("decided_at"),
                Expr::val(decided_at)
                    .cast_as(Alias::new("text"))
                    .cast_as(Alias::new("timestamptz")),
            );
        }
        crate::modules::api::query::execute(db, statement)
    })?;
    if updated == 1 {
        Ok(())
    } else {
        Err(ApiError::Conflict(
            "import plan is no longer pending".to_string(),
        ))
    }
}
