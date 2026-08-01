use axum::http::HeaderMap;

use super::{can_view_system, load_runs_with_flows, ApiError, AppState, Arc, Json, Run, State};

use crate::modules::api::service::process_due_schedules;
use crate::modules::api::service::runs_status::refresh_running_run;

/// List runs operation for the product API server.
pub(crate) async fn list_runs(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Json<Vec<Run>>, ApiError> {
    if let Err(err) = refresh_running_run(&state).await {
        eprintln!("failed to refresh running run: {err}");
    }
    if let Err(err) = process_due_schedules(&state).await {
        eprintln!("failed to process schedules: {err}");
    }
    let (runs, flows) = load_runs_with_flows(&state)?;
    let mut visible = Vec::new();
    for item in runs {
        let Some(system_id) = super::run_belongs_to_viewable_system(&item.run, &flows) else {
            continue;
        };
        if can_view_system(&state, &headers, &system_id).await? {
            visible.push(item.run);
        }
    }
    Ok(Json(visible))
}
