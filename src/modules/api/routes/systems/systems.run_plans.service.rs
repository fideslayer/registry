use axum::http::HeaderMap;

use super::{CreateRunPlanRequest, PlannedFlow, RunPlan, RunPlanCommitQuery, RunPlanStatus};
use crate::modules::api::service::{
    create_stored_run_for_flow, flows_route_service::access_policy::SystemAction, load_flow,
    normalized_system_id, require_system_action, require_system_action_origin,
    storage_service::{load_run_plan, load_run_plans_for_commit, save_run_plan},
    systems_route::PlanApproval, systems_service::load_system, ApiError, AppState,
    CreateRunOptions, RunGithubContext,
};

/// Checks the request before any write: a valid commit, at least one Flow, unique Flows and steps.
fn validate_request(request: &CreateRunPlanRequest) -> Result<(), ApiError> {
    request.github.validate()?;
    if request.flows.is_empty() {
        return Err(ApiError::BadRequest("flows must name at least one Flow".to_string()));
    }
    let mut flow_ids = std::collections::HashSet::new();
    for planned in &request.flows {
        if !flow_ids.insert(planned.flow_id.as_str()) {
            return Err(ApiError::BadRequest(format!("flow {} is planned twice", planned.flow_id)));
        }
        if planned.steps.is_empty() {
            return Err(ApiError::BadRequest(format!("flow {} needs at least one step", planned.flow_id)));
        }
        let mut keys = std::collections::HashSet::new();
        for step in &planned.steps {
            if step.key.trim().is_empty() || step.name.trim().is_empty() {
                return Err(ApiError::BadRequest("plan steps need a key and a name".to_string()));
            }
            if !keys.insert(step.key.as_str()) {
                return Err(ApiError::BadRequest(format!("step key {} repeats in flow {}", step.key, planned.flow_id)));
            }
        }
    }
    Ok(())
}

/// Writes a `planning` test plan for one commit. No Run is created.
pub(crate) async fn create_plan(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    request: CreateRunPlanRequest,
) -> Result<RunPlan, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    let (_, author) =
        require_system_action_origin(state, headers, &system_id, SystemAction::TriggerRun).await?;
    validate_request(&request)?;
    state.with_db(|db| {
        for planned in &request.flows {
            let flow = load_flow(db, &planned.flow_id)?.ok_or(ApiError::NotFound)?;
            if flow.system_id.as_deref() != Some(system_id.as_str()) {
                return Err(ApiError::BadRequest(format!("flow {} belongs to another System", planned.flow_id)));
            }
        }
        Ok(())
    })?;
    let plan = RunPlan {
        id: uuid::Uuid::new_v4().to_string(),
        system_id,
        github: request.github,
        flows: request.flows,
        author,
        created_at: crate::modules::api::clock::now_rfc3339(),
        status: RunPlanStatus::Planning,
        run_ids: Vec::new(),
    };
    state.with_db(|db| save_run_plan(db, &plan))?;
    Ok(plan)
}

/// Reads one test plan of a System.
pub(crate) async fn get_plan(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    plan_id: &str,
) -> Result<RunPlan, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::ViewSystem).await?;
    state
        .with_db(|db| load_run_plan(db, &system_id, plan_id))?
        .ok_or(ApiError::NotFound)
}

/// Lists the test plans of a System for one repository identity and commit, newest first.
pub(crate) async fn list_plans(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    query: &RunPlanCommitQuery,
) -> Result<Vec<RunPlan>, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::ViewSystem).await?;
    state.with_db(|db| {
        load_run_plans_for_commit(db, &system_id, &query.repository_id, &query.sha)
    })
}

/// Approves a `planning` plan and creates one Run per planned Flow, recording each Run on the plan.
pub(crate) async fn approve_plan(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    plan_id: &str,
) -> Result<RunPlan, ApiError> {
    let system_id = normalized_system_id(system_id)?;
    require_system_action(state, headers, &system_id, SystemAction::TriggerRun).await?;
    let system = load_system(state, &system_id)?.ok_or(ApiError::NotFound)?;
    if system.plan_approval == PlanApproval::Person {
        return Err(ApiError::UnprocessableEntity("person plan approval is coming soon".to_string()));
    }
    let mut plan = state
        .with_db(|db| load_run_plan(db, &system_id, plan_id))?
        .ok_or(ApiError::NotFound)?;
    if plan.status != RunPlanStatus::Planning {
        return Err(ApiError::Conflict("plan is already approved".to_string()));
    }
    // Claim the plan before any Run exists, so a second approval cannot create the Runs again.
    plan.status = RunPlanStatus::Approved;
    let claimed = state.with_db(|db| claim_planning(db, &plan))?;
    if !claimed {
        return Err(ApiError::Conflict("plan is already approved".to_string()));
    }
    let created = create_runs(state, &plan.flows, &plan.github).await;
    // shortcut: a failed Run creation keeps the Runs made so far and a retry cannot redo them, upgrade: one transaction for all Runs.
    plan.run_ids = created.run_ids;
    state.with_db(|db| save_run_plan(db, &plan))?;
    created.result?;
    Ok(plan)
}

/// Creates one ready Run per planned Flow, in plan order, and returns the Run ids made so far.
async fn create_runs(
    state: &AppState,
    flows: &[PlannedFlow],
    github: &RunGithubContext,
) -> CreatedRuns {
    let mut run_ids = Vec::new();
    for planned in flows {
        let flow = match state.with_db(|db| load_flow(db, &planned.flow_id)) {
            Ok(Some(flow)) => flow,
            Ok(None) => return CreatedRuns { run_ids, result: Err(ApiError::NotFound) },
            Err(error) => return CreatedRuns { run_ids, result: Err(error) },
        };
        let options = CreateRunOptions { environment: None, github: Some(github.clone()) };
        match create_stored_run_for_flow(state, &flow, options).await {
            Ok(stored) => run_ids.push(stored.run.id),
            Err(error) => return CreatedRuns { run_ids, result: Err(error) },
        }
    }
    CreatedRuns { run_ids, result: Ok(()) }
}

/// Run ids made by an approval, with the first failure that stopped it.
struct CreatedRuns {
    /// Runs created before any failure.
    run_ids: Vec<String>,
    /// `Ok` when every planned Flow has a Run.
    result: Result<(), ApiError>,
}

/// Sets a plan to `approved` only while it still plans. Returns `false` when another approval won.
fn claim_planning(db: &mut postgres::Client, plan: &RunPlan) -> Result<bool, ApiError> {
    let current = load_run_plan(db, &plan.system_id, &plan.id)?;
    if current.is_none_or(|current| current.status != RunPlanStatus::Planning) {
        return Ok(false);
    }
    save_run_plan(db, plan)?;
    Ok(true)
}

/// Returns whether a System has a `planning` plan for one repository identity and commit.
pub(crate) fn planning_plan_exists(
    state: &AppState,
    system_id: &str,
    repository_id: &str,
    head_sha: &str,
) -> Result<bool, ApiError> {
    let plans = state.with_db(|db| load_run_plans_for_commit(db, system_id, repository_id, head_sha))?;
    Ok(plans.iter().any(|plan| plan.status == RunPlanStatus::Planning))
}
