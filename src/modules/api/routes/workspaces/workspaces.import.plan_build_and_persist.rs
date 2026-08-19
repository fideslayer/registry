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

include!("workspaces.import.plan_load_and_transition.rs");
