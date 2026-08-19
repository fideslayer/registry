use axum::http::HeaderMap;

use super::{
    authorize_system_member, count_system_members, delete_system_member, load_system_members,
    save_system_member, SystemMember, SystemMemberRole,
};
use crate::modules::api::service::{
    flows_route_service::access_policy::SystemAction, user_management::authenticated_principal,
    ApiError, AppState,
};

/// Lists members for one shared System after authorizing access management.
pub(crate) async fn list_system_members(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
) -> Result<Vec<SystemMember>, ApiError> {
    let principal =
        authenticated_principal(headers, &state.client, &state.settings.user_management).await?;
    state.with_db(|db| {
        require_member_action(
            db,
            system_id,
            &principal.user_id,
            SystemAction::ManageAccess,
        )?;
        load_system_members(db, system_id)
    })
}

/// Creates or updates one member for one shared System.
pub(crate) async fn upsert_system_member(
    state: &AppState,
    headers: &HeaderMap,
    system_id: String,
    user_id: String,
    role: SystemMemberRole,
) -> Result<SystemMember, ApiError> {
    let principal =
        authenticated_principal(headers, &state.client, &state.settings.user_management).await?;
    let member = SystemMember {
        system_id,
        user_id,
        role,
    };
    state.with_db(|db| {
        if count_system_members(db, &member.system_id)? == 0 {
            validate_initial_owner(&principal.user_id, &member.user_id, &member.role)?;
        } else {
            require_member_action(
                db,
                &member.system_id,
                &principal.user_id,
                SystemAction::ManageAccess,
            )?;
        }
        save_system_member(db, &member)?;
        Ok(member)
    })
}

/// Deletes one member from one shared System and returns the remaining members.
pub(crate) async fn remove_system_member(
    state: &AppState,
    headers: &HeaderMap,
    system_id: &str,
    user_id: &str,
) -> Result<Vec<SystemMember>, ApiError> {
    let principal =
        authenticated_principal(headers, &state.client, &state.settings.user_management).await?;
    state.with_db(|db| {
        require_member_action(
            db,
            system_id,
            &principal.user_id,
            SystemAction::ManageAccess,
        )?;
        if is_final_owner_removal(
            &principal.user_id,
            user_id,
            count_system_members(db, system_id)?,
        ) {
            return Err(ApiError::BadRequest(
                "cannot remove the final owner from a System".to_string(),
            ));
        }
        delete_system_member(db, system_id, user_id)?;
        load_system_members(db, system_id)
    })
}

/// Validates that an empty System membership set starts with the acting owner.
pub(crate) fn validate_initial_owner(
    principal_user_id: &str,
    member_user_id: &str,
    role: &SystemMemberRole,
) -> Result<(), ApiError> {
    if principal_user_id == member_user_id && *role == SystemMemberRole::Owner {
        Ok(())
    } else {
        Err(ApiError::Forbidden)
    }
}

/// Returns whether a member removal would remove the final owner.
pub(crate) fn is_final_owner_removal(
    principal_user_id: &str,
    member_user_id: &str,
    member_count: u64,
) -> bool {
    principal_user_id == member_user_id && member_count == 1
}

/// Performs the `require_member_action` internal operation.
fn require_member_action(
    db: &mut postgres::Client,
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
