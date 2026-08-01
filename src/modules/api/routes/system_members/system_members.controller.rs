use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use serde::Deserialize;

use super::{
    authorize_system_member, count_system_members, delete_system_member, load_system_members,
    save_system_member, SystemMember, SystemMemberRole,
};
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, ApiError, AppState,
};

const USER_ID_HEADER: &str = "x-startup-user-id";

#[derive(Debug, Deserialize)]
/// Request body for changing one System member role.
pub(crate) struct UpsertSystemMemberRequest {
    /// Role to assign to the user for this System.
    pub(crate) role: SystemMemberRole,
}

/// Lists members for one shared System.
pub(crate) async fn list_system_members(
    State(state): State<Arc<AppState>>,
    Path(system_id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Vec<SystemMember>>, ApiError> {
    let user_id = principal_user_id(&headers)?;
    let db = state.lock_db()?;
    require_member_action(&db, &system_id, &user_id, SystemAction::ManageAccess)?;
    Ok(Json(load_system_members(&db, &system_id)?))
}

/// Creates or updates one member for one shared System.
pub(crate) async fn upsert_system_member(
    State(state): State<Arc<AppState>>,
    Path((system_id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(request): Json<UpsertSystemMemberRequest>,
) -> Result<Json<SystemMember>, ApiError> {
    let principal_id = principal_user_id(&headers)?;
    let db = state.lock_db()?;
    if count_system_members(&db, &system_id)? == 0 {
        if principal_id != user_id || request.role != SystemMemberRole::Owner {
            return Err(ApiError::Forbidden);
        }
    } else {
        require_member_action(&db, &system_id, &principal_id, SystemAction::ManageAccess)?;
    }
    let member = SystemMember {
        system_id,
        user_id,
        role: request.role,
    };
    save_system_member(&db, &member)?;
    Ok(Json(member))
}

/// Deletes one member from one shared System.
pub(crate) async fn remove_system_member(
    State(state): State<Arc<AppState>>,
    Path((system_id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<Vec<SystemMember>>, ApiError> {
    let principal_id = principal_user_id(&headers)?;
    let db = state.lock_db()?;
    require_member_action(&db, &system_id, &principal_id, SystemAction::ManageAccess)?;
    if principal_id == user_id && count_system_members(&db, &system_id)? == 1 {
        return Err(ApiError::BadRequest(
            "cannot remove the final owner from a System".to_string(),
        ));
    }
    delete_system_member(&db, &system_id, &user_id)?;
    Ok(Json(load_system_members(&db, &system_id)?))
}

fn principal_user_id(headers: &HeaderMap) -> Result<String, ApiError> {
    headers
        .get(USER_ID_HEADER)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
        .ok_or(ApiError::Unauthorized)
}

fn require_member_action(
    db: &rusqlite::Connection,
    system_id: &str,
    user_id: &str,
    action: SystemAction,
) -> Result<(), ApiError> {
    if authorize_system_member(db, system_id, user_id, action)? {
        Ok(())
    } else {
        Err(ApiError::Forbidden)
    }
}
