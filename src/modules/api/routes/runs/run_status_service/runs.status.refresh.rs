use super::{load_runs, merge_from_manager, save_run, ApiError, AppState, Arc, RunStatus, Value};

/// Refreshes the active run from the manager status endpoint.
pub(crate) async fn refresh_running_run(state: &Arc<AppState>) -> Result<(), ApiError> {
    let running = state.with_db(|db| {
        Ok(load_runs(db)?.into_iter().find(|item| {
            matches!(
                item.run.status,
                RunStatus::Running | RunStatus::Initializing
            )
        }))
    })?;
    let Some(mut stored) = running else {
        return Ok(());
    };

    let response = state
        .client
        .get(format!("{}/status", state.settings.manager_base_url))
        .send()
        .await?;
    if !response.status().is_success() {
        return Ok(());
    }
    let status: Value = response.json().await?;
    let had_pass =
        stored.run.review_decision == Some(crate::modules::api::service::ReviewDecision::Pass);
    merge_from_manager(&mut stored, &status);

    state.with_db(|db| save_run(db, &stored))?;
    if had_pass && stored.run.review_decision.is_none() {
        tracing::info!(run_id = %stored.run.id, "cleared an earlier pass: the Run had no result");
    }
    Ok(())
}
