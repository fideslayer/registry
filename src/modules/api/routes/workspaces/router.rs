use std::sync::Arc;

use axum::{
    extract::DefaultBodyLimit,
    routing::{get, patch, post},
    Router,
};

use crate::modules::api::service::{
    archive_workspace, clean_orphaned_workspaces, create_workspace, create_workspace_membership,
    decide_workspace_import, delete_workspace_data, delete_workspace_membership, export_workspace,
    get_workspace, import_workspace, list_workspace_memberships, list_workspaces,
    plan_workspace_import, refuse_orphans_method, update_workspace, update_workspace_membership,
    AppState, ORPHANS_BODY_LIMIT_BYTES,
};

/// Builds every Workspace-owned Registry route.
pub(crate) fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/workspaces", get(list_workspaces).post(create_workspace))
        .route(
            "/workspaces/{workspace_id}",
            get(get_workspace)
                .patch(update_workspace)
                .delete(delete_workspace_data),
        )
        .route(
            "/admin/orphaned-workspaces",
            post(clean_orphaned_workspaces)
                .layer(DefaultBodyLimit::max(ORPHANS_BODY_LIMIT_BYTES))
                .fallback(refuse_orphans_method),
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
            "/workspaces/{workspace_id}/memberships/{user_id}",
            patch(update_workspace_membership).delete(delete_workspace_membership),
        )
}
