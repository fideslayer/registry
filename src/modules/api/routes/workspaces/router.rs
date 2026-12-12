use std::sync::Arc;

use axum::{
    routing::{delete, get, patch, post},
    Router,
};

use crate::modules::api::service::{
    archive_workspace, create_workspace, create_workspace_invitation, create_workspace_membership,
    decide_workspace_import, delete_workspace_invitation, delete_workspace_membership,
    export_workspace, get_workspace, import_workspace, list_workspace_invitations,
    list_workspace_memberships, list_workspaces, plan_workspace_import, update_workspace,
    update_workspace_membership, AppState,
};

/// Builds every Workspace-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/workspaces", get(list_workspaces).post(create_workspace))
        .route(
            "/workspaces/{workspace_id}",
            get(get_workspace).patch(update_workspace),
        )
        .route("/workspaces/{workspace_id}/export", get(export_workspace))
        .route("/workspaces/{workspace_id}/import", post(import_workspace))
        .route(
            "/workspaces/{workspace_id}/import/plan",
            post(plan_workspace_import),
        )
        .route(
            "/workspaces/{workspace_id}/import/plans/{plan_id}/decision",
            post(decide_workspace_import),
        )
        .route(
            "/workspaces/{workspace_id}/archive",
            post(archive_workspace),
        )
        .route(
            "/workspaces/{workspace_id}/memberships",
            get(list_workspace_memberships).post(create_workspace_membership),
        )
        .route(
            "/workspaces/{workspace_id}/invitations",
            get(list_workspace_invitations).post(create_workspace_invitation),
        )
        .route(
            "/workspaces/{workspace_id}/invitations/{invitation_id}",
            delete(delete_workspace_invitation),
        )
        .route(
            "/workspaces/{workspace_id}/memberships/{user_id}",
            patch(update_workspace_membership).delete(delete_workspace_membership),
        )
}
