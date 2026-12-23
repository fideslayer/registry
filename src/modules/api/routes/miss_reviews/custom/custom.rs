use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use serde::{Deserialize, Serialize};

use super::store;
use crate::modules::api::service::flows_route_service::access_policy::SystemAction;
use crate::modules::api::service::miss_cause::{Improvement, ImprovementKind, ImprovementState};
use crate::modules::api::service::miss_types::MissReport;
use crate::modules::api::service::{normalized_system_id, require_system_action, ApiError, AppState};

/// Request body of `add_miss_action`: an improvement the user wrote.
#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub(crate) struct AddMissActionRequest {
    /// Kind of improvement.
    pub(crate) kind: ImprovementKind,
    /// Short title.
    pub(crate) title: String,
    /// What applying it changes.
    pub(crate) detail: String,
}

/// Appends an offered improvement with the next free `custom-<n>` id.
pub(super) fn add(
    state: &AppState,
    system_id: &str,
    miss_id: &str,
    request: &AddMissActionRequest,
) -> Result<MissReport, ApiError> {
    let (title, detail) = (request.title.trim(), request.detail.trim());
    if title.is_empty() || detail.is_empty() {
        return Err(ApiError::BadRequest("title and detail are required".to_string()));
    }
    let mut report = store::load(state, system_id, miss_id)?;
    let next = report
        .actions
        .iter()
        .filter_map(|action| action.id.strip_prefix("custom-")?.parse::<u32>().ok())
        .max()
        .unwrap_or(0)
        + 1;
    report.actions.push(Improvement {
        id: format!("custom-{next}"),
        kind: request.kind,
        title: title.to_string(),
        detail: detail.to_string(),
        state: ImprovementState::Offered,
    });
    store::save(state, &report)?;
    Ok(report)
}

/// Adds an improvement the user wrote to a miss report. Apply it with the apply route.
#[utoipa::path(
    post,
    path = "/api/v1/systems/{system_id}/miss-reviews/{miss_id}/actions",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        ("miss_id" = String, Path, description = "Miss report identifier")
    ),
    request_body = AddMissActionRequest,
    responses(
        (status = 200, description = "The report with the new offered action", body = MissReport),
        (status = 400, description = "Blank title or detail"),
        (status = 403, description = "No edit access to the System"),
        (status = 404, description = "Report not found")
    )
)]
pub(crate) async fn add_miss_action(
    State(state): State<Arc<AppState>>,
    Path((system_id, miss_id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(request): Json<AddMissActionRequest>,
) -> Result<Json<MissReport>, ApiError> {
    let system_id = normalized_system_id(&system_id)?;
    require_system_action(&state, &headers, &system_id, SystemAction::EditFlow).await?;
    Ok(Json(add(&state, &system_id, &miss_id, &request)?))
}
