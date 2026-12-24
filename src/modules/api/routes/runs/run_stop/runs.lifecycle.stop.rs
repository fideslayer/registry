use axum::http::HeaderMap;

use super::{ApiError, AppState, Run, Value};
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::runs_lifecycle_authorized_access::load_authorized_run;

/// Authorizes, asks the manager to stop, and persists the stopped run.
pub(crate) async fn stop_run(
    state: &std::sync::Arc<AppState>,
    headers: &HeaderMap,
    run_id: String,
) -> Result<Run, ApiError> {
    let mut stored = load_authorized_run(state, headers, &run_id, SystemAction::TriggerRun).await?;
    let result = match state
        .client
        .post(format!("{}/stop", state.settings.manager_base_url))
        .json(&serde_json::json!({}))
        .send()
        .await
    {
        Ok(response) if response.status().is_success() => Ok(response.json::<Value>().await?),
        Ok(response) => Err(format!("HTTP {}", response.status())),
        Err(error) => {
            tracing::error!(error = %error, "run manager stop request failed");
            Err(if error.is_timeout() {
                "the run manager did not answer in time".to_string()
            } else {
                "the run manager could not be reached".to_string()
            })
        }
    };
    super::runs_lifecycle_stop_outcome::apply_manager_stop_result(&mut stored, result);
    super::runs_lifecycle_persistence::save_stored_run(state, &stored)?;
    crate::modules::api::service::github_app_checks::publish_pr_check(state, &run_id);
    Ok(stored.run)
}
