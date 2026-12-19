use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};

use super::delete_store::delete_workspace_rows;
use crate::modules::api::service::{verified_subject, ApiError, AppState};

/// Deletes every Registry row of one Workspace: Systems, Flows, Runs, Reports, memberships and settings.
///
/// Only Auth Service calls this, with a scoped registry token issued for the same Workspace. The check
/// reads the token signature and claims only, so a retry still works after Auth Service removed the
/// Workspace and its roles. A Workspace with no rows returns `204` too, so a retry is safe.
#[utoipa::path(
    delete,
    path = "/api/v1/workspaces/{workspace_id}",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    responses(
        (status = 204, description = "Every row of the Workspace is deleted, or none was left"),
        (status = 401, description = "The bearer is not a scoped registry token for this Workspace")
    )
)]
pub(crate) async fn delete_workspace_data(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    state.settings.user_management.validate_for_startup()?;
    verified_subject(&headers, &state.client, &workspace_id)
        .await?
        .ok_or(ApiError::Unauthorized)?;
    state.with_db(|db| delete_workspace_rows(db, &workspace_id))?;
    tracing::info!(workspace_id = %workspace_id, "deleted all Registry data of the Workspace");
    Ok(StatusCode::NO_CONTENT)
}
