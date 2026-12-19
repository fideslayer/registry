use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};

use super::delete_store::delete_workspace_rows;
use crate::modules::api::service::{require_scoped_workspace_action, ApiError, AppState};

/// Deletes every Registry row of one Workspace: Systems, Flows, Runs, Reports, memberships and settings.
///
/// The bearer must be a scoped registry token issued for the same Workspace, and its holder must hold
/// the `delete` action there, which Auth Service decides from the persisted membership. So a viewer's
/// or a removed member's token is refused, and Auth Service must call this before it removes the
/// Workspace and its memberships. A Workspace with no rows returns `204` too, so a retry is safe.
/// Files in the artifacts directory are not rows and stay.
#[utoipa::path(
    delete,
    path = "/api/v1/workspaces/{workspace_id}",
    params(("workspace_id" = String, Path, description = "Workspace identifier")),
    responses(
        (status = 204, description = "Every row of the Workspace is deleted, or none was left"),
        (status = 401, description = "The bearer is not a scoped registry token for this Workspace"),
        (status = 403, description = "Auth Service does not allow the token holder to delete the Workspace")
    )
)]
pub(crate) async fn delete_workspace_data(
    State(state): State<Arc<AppState>>,
    Path(workspace_id): Path<String>,
    headers: HeaderMap,
) -> Result<StatusCode, ApiError> {
    require_scoped_workspace_action(&state, &headers, &workspace_id, "delete").await?;
    state.with_db(|db| delete_workspace_rows(db, &workspace_id))?;
    tracing::info!(workspace_id = %workspace_id, "deleted all Registry data of the Workspace");
    Ok(StatusCode::NO_CONTENT)
}
