use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use postgres::Client;
use serde::Deserialize;

use super::{
    authorize_system_member, count_system_members, delete_system_member, load_system_members,
    save_system_member, SystemMember, SystemMemberRole,
};
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, user_management::authenticated_principal,
    ApiError, AppState,
};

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
    let principal =
        authenticated_principal(&headers, &state.client, &state.settings.user_management).await?;
    let mut db = state.lock_db()?;
    require_member_action(
        &mut db,
        &system_id,
        &principal.user_id,
        SystemAction::ManageAccess,
    )?;
    Ok(Json(load_system_members(&mut db, &system_id)?))
}

/// Creates or updates one member for one shared System.
pub(crate) async fn upsert_system_member(
    State(state): State<Arc<AppState>>,
    Path((system_id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
    Json(request): Json<UpsertSystemMemberRequest>,
) -> Result<Json<SystemMember>, ApiError> {
    let principal =
        authenticated_principal(&headers, &state.client, &state.settings.user_management).await?;
    let mut db = state.lock_db()?;
    if count_system_members(&mut db, &system_id)? == 0 {
        if principal.user_id != user_id || request.role != SystemMemberRole::Owner {
            return Err(ApiError::Forbidden);
        }
    } else {
        require_member_action(
            &mut db,
            &system_id,
            &principal.user_id,
            SystemAction::ManageAccess,
        )?;
    }
    let member = SystemMember {
        system_id,
        user_id,
        role: request.role,
    };
    save_system_member(&mut db, &member)?;
    Ok(Json(member))
}

/// Deletes one member from one shared System.
pub(crate) async fn remove_system_member(
    State(state): State<Arc<AppState>>,
    Path((system_id, user_id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Json<Vec<SystemMember>>, ApiError> {
    let principal =
        authenticated_principal(&headers, &state.client, &state.settings.user_management).await?;
    let mut db = state.lock_db()?;
    require_member_action(
        &mut db,
        &system_id,
        &principal.user_id,
        SystemAction::ManageAccess,
    )?;
    if principal.user_id == user_id && count_system_members(&mut db, &system_id)? == 1 {
        return Err(ApiError::BadRequest(
            "cannot remove the final owner from a System".to_string(),
        ));
    }
    delete_system_member(&mut db, &system_id, &user_id)?;
    Ok(Json(load_system_members(&mut db, &system_id)?))
}

fn require_member_action(
    db: &mut Client,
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
