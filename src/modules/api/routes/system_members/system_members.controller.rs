use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;

use super::{
    service::{
        list_system_members as list_system_members_service,
        remove_system_member as remove_system_member_service,
        upsert_system_member as upsert_system_member_service,
    },
    SystemMember, SystemMemberRole,
};
use crate::modules::api::service::{ApiError, AppState};

#[derive(Debug, Deserialize, utoipa::ToSchema)]
/// Request body for changing one System member role.
pub(crate) struct UpsertSystemMemberRequest {
    /// Role to assign to the user for this System.
    pub(crate) role: SystemMemberRole,
}

/// Lists members for one shared System.
#[utoipa::path(
    get,
    path = "/api/v1/systems/{system_id}/members",
    params(("system_id" = String, Path, description = "Persisted System identifier")),
    responses((status = 200, description = "System members", body = [SystemMember]))
)]
pub(crate) async fn list_system_members(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<SystemMember>>, ApiError> {
    Ok(Json(
        list_system_members_service(&state, &headers, &system_id).await?,
    ))
}

/// Creates or updates one member for one shared System.
#[utoipa::path(
    put,
    path = "/api/v1/systems/{system_id}/members/{user_id}",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        ("user_id" = String, Path, description = "Stable user identifier")
    ),
    request_body = UpsertSystemMemberRequest,
    responses((status = 200, description = "Upserted system member", body = SystemMember))
)]
pub(crate) async fn upsert_system_member(
    State(state): State<Arc<AppState>>,
    Path((system_id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(request): Json<UpsertSystemMemberRequest>,
) -> Result<Json<SystemMember>, ApiError> {
    Ok(Json(
        upsert_system_member_service(&state, &headers, system_id, user_id, request.role).await?,
    ))
}

/// Deletes one member from one shared System.
#[utoipa::path(
    delete,
    path = "/api/v1/systems/{system_id}/members/{user_id}",
    params(
        ("system_id" = String, Path, description = "Persisted System identifier"),
        ("user_id" = String, Path, description = "Stable user identifier")
    ),
    responses((status = 200, description = "Remaining system members", body = [SystemMember]))
)]
pub(crate) async fn remove_system_member(
    State(state): State<Arc<AppState>>,
    Path((system_id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<Vec<SystemMember>>, ApiError> {
    Ok(Json(
        remove_system_member_service(&state, &headers, &system_id, &user_id).await?,
    ))
}
