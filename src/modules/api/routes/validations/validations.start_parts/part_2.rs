/// Performs the `load_requested_flows` internal operation.
fn load_requested_flows(
    state: &super::AppState,
    flow_ids: &[String],
) -> Result<Vec<Flow>, super::ApiError> {
    state.with_db(|db| {
        let mut flows = Vec::new();
        for flow_id in flow_ids {
            let flow = load_flow(db, flow_id)?.ok_or_else(|| {
                super::ApiError::BadRequest(format!("flow '{flow_id}' is not configured"))
            })?;
            flows.push(flow);
        }
        Ok(flows)
    })
}

/// Performs the `start_runs` internal operation.
async fn start_runs(
    state: &super::AppState,
    flows: &[Flow],
    environment: &super::EnvironmentRef,
) -> Result<Vec<Run>, super::ApiError> {
    let mut runs = Vec::new();
    for flow in flows {
        let stored =
            create_stored_run_for_flow(state, flow, create_options(environment.clone())).await?;
        runs.push(stored.run);
    }
    Ok(runs)
}

/// Performs the `create_options` internal operation.
const fn create_options(environment: super::EnvironmentRef) -> CreateRunOptions {
    CreateRunOptions {
        environment: Some(environment),
    }
}

/// Performs the `validation_for_request` internal operation.
fn validation_for_request(
    change_context: serde_json::Value,
    environment: super::EnvironmentRef,
    flows: &[Flow],
    runs: &[Run],
) -> Validation {
    let now = super::now_iso();
    Validation {
        id: super::Uuid::new_v4().to_string(),
        change_context,
        environment,
        flow_ids: flows.iter().map(|flow| flow.id.clone()).collect(),
        run_ids: runs.iter().map(|run| run.id.clone()).collect(),
        status: ValidationStatus::Running,
        synthesis: None,
        created_at: now.clone(),
        updated_at: now,
    }
}

/// Performs the `normalize_ids` internal operation.
fn normalize_ids(ids: Vec<String>, error: &str) -> Result<Vec<String>, super::ApiError> {
    let ids = ids
        .into_iter()
        .map(|id| id.trim().to_string())
        .filter(|id| !id.is_empty())
        .collect::<Vec<_>>();
    if ids.is_empty() {
        return Err(super::ApiError::BadRequest(error.to_string()));
    }
    Ok(ids)
}

/// Performs the `stored_runs_from_runs` internal operation.
fn stored_runs_from_runs(runs: &[Run]) -> Vec<StoredRun> {
    runs.iter()
        .cloned()
        .map(|run| StoredRun {
            run,
            manager_current: None,
            manager_last_result: None,
            manager_langsmith: None,
            trace_id: None,
            traceparent: None,
            harness_job_id: None,
            child_results: None,
        })
        .collect()
}

#[cfg(test)]
#[path = "../validations.start_tests.rs"]
mod tests;
